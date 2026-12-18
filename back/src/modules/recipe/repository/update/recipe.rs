use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    app_error::AppError,
    models::{db_ingredient::DbIngredient, db_recipe::DbRecipe, db_recipe_step::DbRecipeStep},
    modules::recipe::repository::{RecipeRepository, create::types::CreateDbRecipeParams},
};

use super::types::UpdateRecipeResult;

impl RecipeRepository {
    pub async fn update_recipe(
        &self,
        id: Uuid,
        db_recipe: CreateDbRecipeParams,
    ) -> Result<UpdateRecipeResult, AppError> {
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

        let recipe = sqlx::query_as!(
            DbRecipe,
            r#"
              INSERT INTO kitchen.db_recipe (id, name, description, prep_time, cook_time)
              VALUES ($1, $2, $3, $4, $5)
              ON CONFLICT (id)
              DO UPDATE SET
                name = EXCLUDED.name,
                description = EXCLUDED.description,
                cook_time = EXCLUDED.cook_time,
                prep_time = EXCLUDED.prep_time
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
            id,
            name,
            description,
            prep_time,
            cook_time
        )
        .fetch_one(&mut *tx)
        .await?;

        self.delete_ingredients_by_recipe_id(recipe.id, &mut tx)
            .await?;
        let recipe_ingredients: Vec<DbIngredient> = if ingredients.len() > 0 {
            self.create_ingredients_on_recipe(recipe.id, ingredients, &mut tx)
                .await?
        } else {
            vec![]
        };

        self.delete_directions_by_recipe_id(recipe.id, &mut tx)
            .await?;
        let recipe_directions: Vec<DbRecipeStep> = if directions.len() > 0 {
            self.create_steps_on_recipe(recipe.id, directions, &mut tx)
                .await?
        } else {
            vec![]
        };

        self.delete_tags_by_recipe_id(recipe.id, &mut tx).await?;
        let tags = if tag_ids.len() > 0 {
            let tags_on_recipes = self
                .create_tags_on_recipe(recipe.id, tag_ids, &mut tx)
                .await?;
            let tags_ids = tags_on_recipes
                .iter()
                .map(|tag_on_recipe| tag_on_recipe.tag_id)
                .collect();
            self.get_tags_by_id(tags_ids, &mut tx).await?
        } else {
            vec![]
        };

        tx.commit().await?;

        let result = (recipe, recipe_ingredients, recipe_directions, tags);
        let serialized = serde_json::to_string(&result).unwrap();
        self.set_cached_recipe_by_id(id.to_string(), serialized)
            .await?;

        Ok(result)
    }

    pub async fn update_recipe_image_key(
        &self,
        id: Uuid,
        key: Option<&String>,
    ) -> Result<(), AppError> {
        sqlx::query!(
            r#"
              UPDATE kitchen.db_recipe
              SET image_key = $2
              WHERE id = $1
            "#,
            id,
            key,
        )
        .execute(&self.db_pool)
        .await?;

        match self.delete_cached_recipe_by_id(id.to_string()).await {
            _ => {}
        };

        Ok(())
    }
}
