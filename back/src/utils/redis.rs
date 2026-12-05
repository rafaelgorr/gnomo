use deadpool_redis::{Config, CreatePoolError, Pool, Runtime};

pub async fn create_redis_connection_pool() -> Result<Pool, CreatePoolError> {
    let redis_url = if cfg!(test) {
        String::from("redis://127.0.0.1:6380/")
    } else {
        if cfg!(debug_assertions) {
            String::from("redis://127.0.0.1:6379/")
        } else {
            String::from("redis://redis:6381/")
        }
    };

    let config = Config::from_url(redis_url);
    let pool = config
        .create_pool(Some(Runtime::Tokio1))
        .expect("Failed to create Redis pool");

    Ok(pool)
}
