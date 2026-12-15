use sqlx::Error;
use uuid::Uuid;

use crate::{
    app_error::AppError, models::db_recipe_step::DbRecipeStep,
    modules::recipe::repository::RecipeRepository,
};

impl RecipeRepository {
    pub async fn get_directions_by_recipe_id(
        &self,
        recipe_id: Uuid,
    ) -> Result<Vec<DbRecipeStep>, Error> {
        let query = sqlx::query_as!(
            DbRecipeStep,
            r#"
              SELECT
                S.id,
                S.instruction,
                S.recipe_id
              FROM kitchen.db_recipe_step S
              WHERE S.recipe_id = $1
            "#,
            recipe_id
        )
        .fetch_all(&self.db_pool);

        match query.await {
            Ok(directions) => Ok(directions),
            Err(error) => Err(error),
        }
    }

    pub async fn get_directions_by_recipes(
        &self,
        recipe_ids: &Vec<Uuid>,
    ) -> Result<Vec<DbRecipeStep>, AppError> {
        let query = sqlx::query_as!(
            DbRecipeStep,
            r#"
              SELECT
                S.id,
                S.instruction,
                S.recipe_id
              FROM kitchen.db_recipe_step S
              WHERE S.recipe_id = ANY($1)              
            "#,
            &recipe_ids
        )
        .fetch_all(&self.db_pool);

        match query.await {
            Ok(directions) => Ok(directions),
            Err(error) => Err(AppError::Database(error)),
        }
    }
}
