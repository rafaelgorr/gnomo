use redis::AsyncCommands;
use sqlx::{Error, Pool, Postgres, Transaction};
use uuid::Uuid;

use crate::{
    app_error::AppError,
    contracts::kitchen::models::{RecipeTag, RecipeTagCode},
    models::{
        db_ingredient::DbIngredient, db_recipe::DbRecipe, db_recipe_step::DbRecipeStep,
        db_recipe_tag::DbRecipeTag, db_tags_on_recipes::DbTagsOnRecipe,
    },
    modules::recipe::dto::dtos::{IngredientDto, StepDto},
};

use super::{
    structs::{
        GetDbRecipesResult, GetRecipeRepositoryResult, RepoDbRecipeParams, RepoSearchRecipesParams,
        SearchDbRecipesResult,
    },
    types::{CreateRecipeResult, UpdateRecipeResult},
};

pub struct RecipeRepository {
    db_pool: Pool<Postgres>,
    redis_pool: deadpool_redis::Pool,
}

impl RecipeRepository {
    pub fn new(db_pool: &Pool<Postgres>, redis_pool: &deadpool_redis::Pool) -> Self {
        Self {
            db_pool: db_pool.clone(),
            redis_pool: redis_pool.clone(),
        }
    }

    pub async fn create_tag_for_recipe(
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

    pub async fn create_tags_for_recipe(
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

    pub async fn search_recipes(
        &self,
        params: RepoSearchRecipesParams,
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

    pub async fn get_cached_recipe_by_id(
        &self,
        id: String,
    ) -> Result<String, deadpool_redis::PoolError> {
        let mut connection = self.redis_pool.get().await?;
        let cached = connection.get(id).await?;

        Ok(cached)
    }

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

    async fn insert_ingredients_on_recipe(
        &self,
        recipe_id: Uuid,
        ingredients: Vec<IngredientDto>,
        tx: &mut Transaction<'_, Postgres>,
    ) -> Result<Vec<DbIngredient>, AppError> {
        let mut query_builder: sqlx::QueryBuilder<sqlx::Postgres> =
            sqlx::QueryBuilder::new(" INSERT INTO kitchen.db_ingredient (description, recipe_id) ");

        query_builder.push_values(ingredients, |mut b, ingredient| {
            b.push_bind(ingredient.description).push_bind(recipe_id);
        });

        query_builder.push(" RETURNING id, description, recipe_id");

        let query = query_builder.build_query_as::<DbIngredient>();

        match query.fetch_all(&mut **tx).await {
            Ok(ingredients) => Ok(ingredients),
            Err(error) => Err(AppError::Database(error)),
        }
    }

    async fn insert_steps_on_recipe(
        &self,
        recipe_id: Uuid,
        directions: Vec<StepDto>,
        tx: &mut Transaction<'_, Postgres>,
    ) -> Result<Vec<DbRecipeStep>, AppError> {
        let mut query_builder: sqlx::QueryBuilder<sqlx::Postgres> = sqlx::QueryBuilder::new(
            " INSERT INTO kitchen.db_recipe_step (instruction, recipe_id) ",
        );

        query_builder.push_values(directions, |mut b, step| {
            b.push_bind(step.instruction).push_bind(recipe_id);
        });

        query_builder.push(" RETURNING id, instruction, recipe_id");

        let query = query_builder.build_query_as::<DbRecipeStep>();

        match query.fetch_all(&mut **tx).await {
            Ok(directions) => Ok(directions),
            Err(error) => Err(AppError::Database(error)),
        }
    }

    pub async fn create_recipe(
        &self,
        db_recipe: RepoDbRecipeParams,
    ) -> Result<CreateRecipeResult, AppError> {
        let mut tx: Transaction<'_, Postgres> = self.db_pool.begin().await?;

        let RepoDbRecipeParams {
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
              INSERT INTO kitchen.db_recipe (name, description,cook_time, prep_time)
              VALUES ($1, $2, $3, $4)
              RETURNING 
                id, 
                name, 
                description,
                cook_time,
                prep_time,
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
                .create_tags_for_recipe(recipe.id, tag_ids, &mut tx)
                .await?;
            let tags_ids = tags_on_recipes
                .iter()
                .map(|tag_on_recipe| tag_on_recipe.tag_id)
                .collect();
            tags = self.get_tags_by_id(tags_ids, &mut tx).await?;
        }

        let recipe_ingredients: Vec<DbIngredient> = if ingredients.len() > 0 {
            self.insert_ingredients_on_recipe(recipe.id, ingredients, &mut tx)
                .await?
        } else {
            vec![]
        };
        let recipe_directions: Vec<DbRecipeStep> = if directions.len() > 0 {
            self.insert_steps_on_recipe(recipe.id, directions, &mut tx)
                .await?
        } else {
            vec![]
        };

        tx.commit().await?;

        Ok((recipe, recipe_ingredients, recipe_directions, tags))
    }

    pub async fn remove_ingredients_by_recipe_id(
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

    pub async fn remove_tags_by_recipe_id(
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

    pub async fn remove_directions_by_recipe_id(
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

    pub async fn update_recipe(
        &self,
        id: Uuid,
        db_recipe: RepoDbRecipeParams,
    ) -> Result<UpdateRecipeResult, AppError> {
        let mut tx: Transaction<'_, Postgres> = self.db_pool.begin().await?;

        let RepoDbRecipeParams {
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

        self.remove_ingredients_by_recipe_id(recipe.id, &mut tx)
            .await?;
        let recipe_ingredients: Vec<DbIngredient> = if ingredients.len() > 0 {
            self.insert_ingredients_on_recipe(recipe.id, ingredients, &mut tx)
                .await?
        } else {
            vec![]
        };

        self.remove_directions_by_recipe_id(recipe.id, &mut tx)
            .await?;
        let recipe_directions: Vec<DbRecipeStep> = if directions.len() > 0 {
            self.insert_steps_on_recipe(recipe.id, directions, &mut tx)
                .await?
        } else {
            vec![]
        };

        self.remove_tags_by_recipe_id(recipe.id, &mut tx).await?;
        let tags = if tag_ids.len() > 0 {
            let tags_on_recipes = self
                .create_tags_for_recipe(recipe.id, tag_ids, &mut tx)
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

    pub async fn delete_recipe(&self, id: Uuid) -> Result<(), AppError> {
        let mut tx: Transaction<'_, Postgres> = self.db_pool.begin().await?;
        self.remove_ingredients_by_recipe_id(id, &mut tx).await?;
        self.remove_directions_by_recipe_id(id, &mut tx).await?;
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
}
