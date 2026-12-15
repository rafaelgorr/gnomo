use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{app_error::AppError, modules::recipe::repository::RecipeRepository};

impl RecipeRepository {
    pub async fn delete_ingredients_by_recipe_id(
        &self,
        recipe_id: Uuid,
        tx: &mut Transaction<'_, Postgres>,
    ) -> Result<(), AppError> {
        sqlx::query!(
            r#"
              DELETE FROM kitchen.db_ingredient
              WHERE recipe_id = $1        
            "#,
            recipe_id,
        )
        .execute(&mut **tx)
        .await?;

        Ok(())
    }

    pub async fn delete_tags_by_recipe_id(
        &self,
        recipe_id: Uuid,
        tx: &mut Transaction<'_, Postgres>,
    ) -> Result<(), AppError> {
        sqlx::query!(
            r#"
              DELETE FROM kitchen.db_tags_on_recipes
              WHERE recipe_id = $1        
            "#,
            recipe_id,
        )
        .execute(&mut **tx)
        .await?;

        Ok(())
    }

    pub async fn delete_directions_by_recipe_id(
        &self,
        recipe_id: Uuid,
        tx: &mut Transaction<'_, Postgres>,
    ) -> Result<(), AppError> {
        sqlx::query!(
            r#"
              DELETE FROM kitchen.db_recipe_step
              WHERE recipe_id = $1        
            "#,
            recipe_id,
        )
        .execute(&mut **tx)
        .await?;

        Ok(())
    }

    pub async fn delete_recipe(&self, id: Uuid) -> Result<(), AppError> {
        let mut tx: Transaction<'_, Postgres> = self.db_pool.begin().await?;
        self.delete_ingredients_by_recipe_id(id, &mut tx).await?;
        self.delete_directions_by_recipe_id(id, &mut tx).await?;
        sqlx::query_as!(
            DbRecipe,
            r#"
              DELETE FROM kitchen.db_recipe
              WHERE id = $1                  
            "#,
            id,
        )
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(())
    }
}
