use axum::Router;
use back::app::create_app;
use sqlx::{Pool, Postgres};

use super::{
    aws::spawn_aws_s3_config, prisma::run_prisma8_migrations, redis::spawn_redis_connection_pool,
};

pub struct SpawnAppResult {
    pub app: Router,
    pub redis_pool: deadpool_redis::Pool,
    pub aws_s3: (aws_sdk_s3::Config, String),
}

pub type TestResult = Result<(), Box<dyn std::error::Error + Send + Sync>>;

pub async fn spawn_app(pool: &Pool<Postgres>) -> SpawnAppResult {
    match run_prisma8_migrations(&pool).await {
        Err(error) => panic!("{}", &error.to_string()),
        Ok(_) => {}
    };

    let redis_pool = match spawn_redis_connection_pool().await {
        Ok(connection) => connection,
        Err(error) => panic!("{}", error.to_string()),
    };

    let (s3_config, endpoint_url) = match spawn_aws_s3_config().await {
        Ok(connection) => connection,
        Err(error) => panic!("{}", error.to_string()),
    };

    let app = create_app(&pool, &redis_pool, (&s3_config, endpoint_url.clone())).await;
    SpawnAppResult {
        app,
        redis_pool,
        aws_s3: (s3_config, endpoint_url),
    }
}
