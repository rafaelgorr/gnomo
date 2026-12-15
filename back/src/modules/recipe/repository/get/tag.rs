use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    app_error::AppError,
    contracts::kitchen::models::{RecipeTag, RecipeTagCode},
    models::db_recipe_tag::DbRecipeTag,
    modules::recipe::repository::RecipeRepository,
};

impl RecipeRepository {
    pub async fn get_recipe_tags(&self) -> Result<Vec<DbRecipeTag>, AppError> {
        let recipe_tags = sqlx::query_as!(
            DbRecipeTag,
            r#"
              SELECT
                RT.id,
                RT.code,
                RT.label,
                RT.created_at as "created_at: chrono::NaiveDateTime"
              FROM kitchen.db_recipe_tag RT            
            "#,
        )
        .fetch_all(&self.db_pool)
        .await?;

        Ok(recipe_tags)
    }

    pub async fn get_tags_by_id(
        &self,
        ids: Vec<Uuid>,
        tx: &mut Transaction<'_, Postgres>,
    ) -> Result<Vec<DbRecipeTag>, AppError> {
        let tags = sqlx::query_as!(
            DbRecipeTag,
            r#"
              SELECT 
                RT.id,
                RT.code,
                RT.label,
                RT.created_at as "created_at: chrono::NaiveDateTime"
              FROM kitchen.db_recipe_tag RT
              WHERE
                RT.id = ANY($1)             
            "#,
            &ids,
        )
        .fetch_all(&mut **tx)
        .await?;

        Ok(tags)
    }

    pub async fn get_tag_by_codes(
        &self,
        codes: &Vec<RecipeTagCode>,
    ) -> Result<Vec<DbRecipeTag>, AppError> {
        let codes_str: Vec<String> = codes
            .iter()
            .map(|code| {
                serde_json::to_value(&code)
                    .unwrap()
                    .as_str()
                    .unwrap()
                    .to_string()
            })
            .collect();

        let recipe_tag = sqlx::query_as!(
            DbRecipeTag,
            r#"
              SELECT 
                RT.id,
                RT.code,
                RT.label,
                RT.created_at as "created_at: chrono::NaiveDateTime"
              FROM kitchen.db_recipe_tag RT
              WHERE
                RT.code = ANY($1)           
            "#,
            &codes_str,
        )
        .fetch_all(&self.db_pool)
        .await?;

        Ok(recipe_tag)
    }

    pub async fn get_tag_by_code(&self, code: RecipeTag) -> Result<DbRecipeTag, AppError> {
        let code_str = serde_json::to_string(&code).unwrap();

        let recipe_tag = sqlx::query_as!(
            DbRecipeTag,
            r#"
              SELECT 
                RT.id,
                RT.code,
                RT.label,
                RT.created_at as "created_at: chrono::NaiveDateTime"
              FROM kitchen.db_recipe_tag RT
              WHERE
                RT.code = $1             
            "#,
            code_str,
        )
        .fetch_one(&self.db_pool)
        .await?;

        Ok(recipe_tag)
    }

    pub async fn get_tags_by_recipe_id(
        &self,
        recipe_id: Uuid,
    ) -> Result<Vec<DbRecipeTag>, AppError> {
        let recipe_tag = sqlx::query_as!(
            DbRecipeTag,
            r#"
              SELECT 
                RT.id,
                RT.code,
                RT.label,
                RT.created_at as "created_at: chrono::NaiveDateTime"
              FROM kitchen.db_recipe_tag RT
              INNER JOIN kitchen.db_tags_on_recipes TR ON TR.tag_id = RT.id
              WHERE
                TR.recipe_id = $1
            "#,
            recipe_id,
        )
        .fetch_all(&self.db_pool)
        .await?;

        Ok(recipe_tag)
    }

    pub async fn get_tag_by_id(&self, id: Uuid) -> Result<DbRecipeTag, AppError> {
        let recipe_tag = sqlx::query_as!(
            DbRecipeTag,
            r#"
              SELECT 
                RT.id,
                RT.code,
                RT.label,
                RT.created_at as "created_at: chrono::NaiveDateTime"
              FROM kitchen.db_recipe_tag RT
              WHERE
                RT.id = $1             
            "#,
            id,
        )
        .fetch_one(&self.db_pool)
        .await?;

        Ok(recipe_tag)
    }
}
