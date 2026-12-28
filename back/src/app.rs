use axum::{
    Router,
    http::{
        HeaderValue, Method,
        header::{AUTHORIZATION, CONTENT_TYPE},
    },
};
use sqlx::{Pool, Postgres};

use std::{net::SocketAddr, sync::Arc};

use crate::{
    app_error::fallback_handler,
    app_state::AppState,
    client::{aws::AwsS3Client, openai::OpenAIClient},
    modules,
    utils::shutdown_signal::shutdown_signal,
};

use tower_http::cors::CorsLayer;

pub async fn create_app(
    db_pool: &Pool<Postgres>,
    redis_pool: &deadpool_redis::Pool,
    (s3_config, endpoint_url): (&aws_sdk_s3::Config, String),
) -> Router {
    let aws_s3_client = Arc::new(AwsS3Client::new(s3_config, &endpoint_url));
    let openai_client = Arc::new(OpenAIClient::new());

    let app_state = AppState {
        recipe_service: modules::recipe::create_recipe_module(
            db_pool,
            redis_pool,
            aws_s3_client.clone(),
            openai_client.clone(),
        ),
        aws_s3_client,
        openai_client,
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
