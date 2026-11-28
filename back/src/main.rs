use back::{
    app::{create_app, setup_app_server},
    utils::{connection::connect_to_db, redis::create_redis_connection_pool},
};

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let pool = connect_to_db().await;
    let redis_pool = match create_redis_connection_pool().await {
        Ok(connection) => connection,
        Err(error) => panic!("{}", error.to_string()),
    };
    let app = create_app(&pool, &redis_pool).await;
    setup_app_server(&pool, app).await;

    Ok(())
}
