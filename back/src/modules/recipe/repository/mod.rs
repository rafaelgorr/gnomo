use sqlx::{Pool, Postgres};

pub mod adapters;
pub mod create;
pub mod delete;
pub mod get;
pub mod redis;
pub mod update;

pub struct RecipeRepository {
    pub db_pool: Pool<Postgres>,
    pub redis_pool: deadpool_redis::Pool,
}

impl RecipeRepository {
    pub fn new(db_pool: &Pool<Postgres>, redis_pool: &deadpool_redis::Pool) -> Self {
        Self {
            db_pool: db_pool.clone(),
            redis_pool: redis_pool.clone(),
        }
    }
}
