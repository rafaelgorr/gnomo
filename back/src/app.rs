use axum::{
    Router,
    http::{
        HeaderValue, Method,
        header::{AUTHORIZATION, CONTENT_TYPE},
    },
};
use sqlx::{Pool, Postgres};

use std::net::SocketAddr;

use crate::{
    app_error::fallback_handler, app_state::AppState, modules,
    utils::shutdown_signal::shutdown_signal,
};

use tower_http::cors::CorsLayer;

pub async fn create_app(db_pool: &Pool<Postgres>, redis_pool: &deadpool_redis::Pool) -> Router {
    let app_state = AppState {
        recipe_service: modules::recipe::create_recipe_module(db_pool.clone(), redis_pool.clone()),
    };

    let allowed_origin = "http://localhost:3030"
        .parse::<HeaderValue>()
        .expect("Invalid origin header value");

    let cors = CorsLayer::new()
        .allow_origin(allowed_origin)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([CONTENT_TYPE, AUTHORIZATION]);

    Router::new()
        .merge(modules::recipe::routes::router())
        .with_state(app_state)
        .fallback(fallback_handler)
        .layer(cors)
}

pub async fn setup_app_server(db_pool: &Pool<Postgres>, app: Router) {
    let addr = if cfg!(debug_assertions) {
        SocketAddr::from(([127, 0, 0, 1], 8085))
    } else {
        SocketAddr::from(([0, 0, 0, 0], 8086))
    };
    println!("🚀 Server running at http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    axum::serve(listener, app.into_make_service())
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();

    println!("Server shut down gracefully. Closing DB pool...");
    db_pool.close().await;
}
