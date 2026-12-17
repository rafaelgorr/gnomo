use redis::AsyncCommands;

use crate::app_error::AppError;

use super::RecipeRepository;

impl RecipeRepository {
    pub async fn set_cached_recipe_by_id(&self, id: String, value: String) -> Result<(), AppError> {
        let mut connection = match self.redis_pool.get().await {
            Ok(connection) => connection,
            Err(pool_error) => return Err(AppError::RedisError(pool_error.to_string())),
        };

        match connection.set::<String, String, String>(id, value).await {
            Err(pool_error) => return Err(AppError::RedisError(pool_error.to_string())),
            _ => {}
        };

        Ok(())
    }

    pub async fn get_cached_recipe_by_id(
        &self,
        id: String,
    ) -> Result<String, deadpool_redis::PoolError> {
        let mut connection = self.redis_pool.get().await?;
        let cached = connection.get(id).await?;

        Ok(cached)
    }

    pub async fn delete_cached_recipe_by_id(
        &self,
        id: String,
    ) -> Result<String, deadpool_redis::PoolError> {
        let mut connection = self.redis_pool.get().await?;
        let cached = connection.del(id).await?;

        Ok(cached)
    }
}
