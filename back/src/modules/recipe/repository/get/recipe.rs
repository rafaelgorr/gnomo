use uuid::Uuid;

use crate::{
    app_error::AppError,
    models::db_recipe::DbRecipe,
    modules::recipe::{dto::search::SearchRecipesDto, repository::RecipeRepository},
};

use super::types::{GetDbRecipesResult, GetRecipeRepositoryResult, SearchDbRecipesResult};

impl RecipeRepository {
    pub async fn search_recipes(
        &self,
        params: SearchRecipesDto,
    ) -> Result<Vec<SearchDbRecipesResult>, AppError> {
        let tag_ids: Option<Vec<Uuid>> = match params.tag_ids {
            Some(ids) => {
                let tag_ids: Vec<Uuid> = ids
                    .iter()
                    .map(|id| {
                        if let Ok(tag_id) = Uuid::parse_str(id) {
                            tag_id
                        } else {
                            panic!("Must be a valid UUID");
                        }
                    })
                    .collect();
                Some(tag_ids)
            }
            None => None,
        };

        let query = sqlx::query_as!(
            DbRecipe,
            r#"
              SELECT
                R.id,
                R.name,
                R.description,
                R.cook_time,
                R.prep_time,
                R.image_key,
                R.created_at as "created_at: chrono::NaiveDateTime",
                R.updated_at as "updated_at: chrono::NaiveDateTime",
                R.deleted_at as "deleted_at: chrono::NaiveDateTime"
              FROM kitchen.db_recipe R
              WHERE R.deleted_at IS NULL
                AND ($1::text IS NULL 
                      OR (
                        unaccent(R.name) ILIKE unaccent('%' || $1 || '%') 
                        OR unaccent(R.description) ILIKE unaccent('%' || $1 || '%'))
                      ) 
                AND ($2::uuid[] IS NULL OR EXISTS (
                          SELECT 1
                          FROM kitchen.db_tags_on_recipes TR
                          WHERE TR.recipe_id = R.id
                          AND TR.tag_id = ANY($2) 
                        )
                    )
            "#,
            params.matcher,
            tag_ids.as_deref()
        )
        .fetch_all(&self.db_pool);

        let recipes = match query.await {
            Ok(recipes) => recipes,
            Err(error) => return Err(AppError::Database(error)),
        };
        let mut result: Vec<SearchDbRecipesResult> = vec![];
        for recipe in recipes {
            let tags = self.get_tags_by_recipe_id(recipe.id).await?;
            result.push(SearchDbRecipesResult { recipe, tags });
        }

        Ok(result)
    }

    pub async fn get_recipes(&self) -> Result<Vec<GetDbRecipesResult>, AppError> {
        let query = sqlx::query_as!(
            DbRecipe,
            r#"
              SELECT
                R.id,
                R.name,
                R.description,
                R.cook_time,
                R.prep_time,
                R.image_key,
                R.created_at as "created_at: chrono::NaiveDateTime",
                R.updated_at as "updated_at: chrono::NaiveDateTime",
                R.deleted_at as "deleted_at: chrono::NaiveDateTime"
              FROM kitchen.db_recipe R
              WHERE R.deleted_at IS NULL
            "#,
        )
        .fetch_all(&self.db_pool);

        let recipes = match query.await {
            Ok(recipes) => recipes,
            Err(error) => return Err(AppError::Database(error)),
        };

        let mut result: Vec<GetDbRecipesResult> = vec![];
        for recipe in recipes {
            let tags = self.get_tags_by_recipe_id(recipe.id).await?;
            result.push(GetDbRecipesResult { recipe, tags });
        }

        Ok(result)
    }

    pub async fn get_recipe_by_id(&self, id: Uuid) -> Result<GetRecipeRepositoryResult, AppError> {
        match self.get_cached_recipe_by_id(id.to_string()).await {
            Ok(hit) => {
                match serde_json::from_str(&hit) {
                    Ok(result) => return Ok(result),
                    Err(_) => {}
                };
            }
            _ => {}
        };

        let query = sqlx::query_as!(
            DbRecipe,
            r#"
              SELECT
                R.id,
                R.name,
                R.description,
                R.cook_time,
                R.prep_time,
                R.image_key,
                R.created_at as "created_at: chrono::NaiveDateTime",
                R.updated_at as "updated_at: chrono::NaiveDateTime",
                R.deleted_at as "deleted_at: chrono::NaiveDateTime"
              FROM kitchen.db_recipe R
              WHERE R.deleted_at IS NULL AND R.id = $1
            "#,
            id
        )
        .fetch_one(&self.db_pool);

        let recipe = match query.await {
            Ok(recipe) => recipe,
            Err(_) => return Err(AppError::NotFound),
        };
        let ingredients = self.get_ingredients_by_recipe_id(recipe.id).await?;
        let directions = self.get_directions_by_recipe_id(recipe.id).await?;
        let tags = self.get_tags_by_recipe_id(recipe.id).await?;

        let result = GetRecipeRepositoryResult(recipe, ingredients, directions, tags);

        let serialized = serde_json::to_string(&result).unwrap();
        self.set_cached_recipe_by_id(id.to_string(), serialized)
            .await?;

        Ok(result)
    }
}
