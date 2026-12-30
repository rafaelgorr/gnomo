use back::app_error::AppError;
use sqlx::{Pool, Postgres};

pub trait TestBuilder<Data, R> {
    fn new(data: &Data) -> Self;
    fn build(
        &self,
        db_pool: &Pool<Postgres>,
        redis_pool: &deadpool_redis::Pool,
    ) -> impl Future<Output = Result<R, AppError>> + Send;
}
