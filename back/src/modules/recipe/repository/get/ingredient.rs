use sqlx::Error;
use uuid::Uuid;

use crate::{
    app_error::AppError, models::db_ingredient::DbIngredient,
    modules::recipe::repository::RecipeRepository,
};

impl RecipeRepository {
    pub async fn get_ingredients_by_recipe_id(
        &self,
        recipe_id: Uuid,
    ) -> Result<Vec<DbIngredient>, Error> {
        let query = sqlx::query_as!(
            DbIngredient,
            r#"
              SELECT
                I.id,
                I.description,              
                I.recipe_id
              FROM kitchen.db_ingredient I
              WHERE I.recipe_id = $1
            "#,
            recipe_id
        )
        .fetch_all(&self.db_pool);

        match query.await {
            Ok(ingredients) => Ok(ingredients),
            Err(error) => Err(error),
        }
    }
    pub async fn get_ingredients_by_recipes(
        &self,
        recipe_ids: &Vec<Uuid>,
    ) -> Result<Vec<DbIngredient>, AppError> {
        let query = sqlx::query_as!(
            DbIngredient,
            r#"
              SELECT
                I.id,
                I.description,
                I.recipe_id
              FROM kitchen.db_ingredient I
              WHERE I.recipe_id = ANY($1)              
            "#,
            &recipe_ids
        )
        .fetch_all(&self.db_pool);

        match query.await {
            Ok(ingredients) => Ok(ingredients),
            Err(error) => Err(AppError::Database(error)),
        }
    }
}
