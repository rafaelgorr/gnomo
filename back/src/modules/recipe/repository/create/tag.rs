use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    app_error::AppError, models::db_tags_on_recipes::DbTagsOnRecipe,
    modules::recipe::repository::RecipeRepository,
};

impl RecipeRepository {
    pub async fn create_tag_on_recipe(
        &self,
        tag_id: Uuid,
        recipe_id: Uuid,
    ) -> Result<DbTagsOnRecipe, AppError> {
        let mut tx: Transaction<'_, Postgres> = self.db_pool.begin().await?;

        let tags_on_recipes = sqlx::query_as!(
            DbTagsOnRecipe,
            r#"
              INSERT INTO kitchen.db_tags_on_recipes (recipe_id, tag_id)
              VALUES ($1, $2)              
              RETURNING                 
                recipe_id,
                tag_id,
                assigned_at as "assigned_at: chrono::NaiveDateTime"                   
            "#,
            recipe_id,
            tag_id
        )
        .fetch_one(&mut *tx)
        .await?;

        Ok(tags_on_recipes)
    }

    pub async fn create_tags_on_recipe(
        &self,
        recipe_id: Uuid,
        tag_ids: Vec<Uuid>,
        tx: &mut Transaction<'_, Postgres>,
    ) -> Result<Vec<DbTagsOnRecipe>, AppError> {
        let tags_count_result: Option<i64> = sqlx::query_scalar!(
            " SELECT COUNT(DISTINCT id) FROM kitchen.db_recipe_tag WHERE id = ANY($1)",
            &tag_ids
        )
        .fetch_one(&self.db_pool)
        .await?;

        match tags_count_result {
            Some(tags_count) if tags_count != (tag_ids.len() as i64) => {
                return Err(AppError::NotFound);
            }
            None => return Err(AppError::NotFound),
            _ => {}
        }

        let mut query_builder: sqlx::QueryBuilder<Postgres> = sqlx::QueryBuilder::new(
            r#" INSERT INTO kitchen.db_tags_on_recipes (recipe_id, tag_id) "#,
        );

        query_builder.push_values(tag_ids, |mut b, tag_id| {
            b.push_bind(recipe_id).push_bind(tag_id);
        });

        query_builder.push(r#" RETURNING recipe_id, tag_id, assigned_at "#);

        let tags_on_recipes: Vec<DbTagsOnRecipe> =
            query_builder.build_query_as().fetch_all(&mut **tx).await?;

        Ok(tags_on_recipes)
    }
}
