use sqlx::{Postgres, Transaction};

use crate::{
    app_error::AppError,
    models::{db_ingredient::DbIngredient, db_recipe::DbRecipe, db_recipe_step::DbRecipeStep},
    modules::recipe::repository::RecipeRepository,
};

use super::types::{CreateDbRecipeParams, CreateRecipeResult};

impl RecipeRepository {
    pub async fn create_recipe(
        &self,
        db_recipe: CreateDbRecipeParams,
    ) -> Result<CreateRecipeResult, AppError> {
        let mut tx: Transaction<'_, Postgres> = self.db_pool.begin().await?;

        let CreateDbRecipeParams {
            name,
            description,
            prep_time,
            cook_time,
            ingredients,
            directions,
            tag_ids,
        } = db_recipe;

        let query = sqlx::query_as!(
            DbRecipe,
            r#"
              INSERT INTO kitchen.db_recipe (name, description, cook_time, prep_time)
              VALUES ($1, $2, $3, $4)
              RETURNING 
                id, 
                name, 
                description,
                cook_time,
                prep_time,
                image_key,
                created_at as "created_at: chrono::NaiveDateTime",
                updated_at as "updated_at: chrono::NaiveDateTime",
                deleted_at as "deleted_at: chrono::NaiveDateTime"
        
            "#,
            name,
            description,
            prep_time,
            cook_time
        )
        .fetch_one(&mut *tx);

        let recipe = match query.await {
            Ok(recipe_response) => recipe_response,
            Err(error) => return Err(AppError::Database(error)),
        };

        let mut tags = vec![];
        if tag_ids.len() > 0 {
            let tags_on_recipes = self
                .create_tags_on_recipe(recipe.id, tag_ids, &mut tx)
                .await?;
            let tags_ids = tags_on_recipes
                .iter()
                .map(|tag_on_recipe| tag_on_recipe.tag_id)
                .collect();
            tags = self.get_tags_by_id(tags_ids, &mut tx).await?;
        }

        let recipe_ingredients: Vec<DbIngredient> = if ingredients.len() > 0 {
            self.create_ingredients_on_recipe(recipe.id, ingredients, &mut tx)
                .await?
        } else {
            vec![]
        };
        let recipe_directions: Vec<DbRecipeStep> = if directions.len() > 0 {
            self.create_steps_on_recipe(recipe.id, directions, &mut tx)
                .await?
        } else {
            vec![]
        };

        tx.commit().await?;

        Ok((recipe, recipe_ingredients, recipe_directions, tags))
    }
}
