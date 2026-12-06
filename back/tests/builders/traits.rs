use sqlx::{Pool, Postgres};

pub struct TestPoolConnections {
    pub db_pool: Pool<Postgres>,
    pub redis_pool: deadpool_redis::Pool,
}
pub trait TestBuilder<Data, R> {
    fn new(data: Data) -> Self;
    fn build(
        &self,
        pools: &TestPoolConnections,
    ) -> impl Future<Output = Result<R, sqlx::Error>> + Send;
}
