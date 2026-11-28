use deadpool_redis::{Config, Pool, Runtime};
use testcontainers::{ContainerAsync, runners::AsyncRunner};
use testcontainers_modules::redis::Redis;

pub async fn spawn_redis_pool() -> (Pool, ContainerAsync<Redis>) {
    let container = Redis::default()
        // .with_mapped_port(6379, REDIS_PORT.tcp())
        .start()
        .await
        .expect("Failed to start Redis container");

    let host = container.get_host().await.expect("Redis host");
    let port = container
        .get_host_port_ipv4(6379)
        .await
        .expect("Redis port");

    let cfg = Config::from_url(format!("redis://{host}:{port}/"));
    let pool = cfg
        .create_pool(Some(Runtime::Tokio1))
        .expect("Failed to create Redis pool");

    (pool, container)
}
