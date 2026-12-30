pub mod direction;
pub mod image;
pub mod ingredient;
pub mod tag;
pub mod types;

use std::sync::Arc;

use types::GetRecipesResult;
use uuid::Uuid;

use crate::{
    app_error::AppError,
    client::{aws::AwsS3Client, openai::OpenAIClient},
    models::{
        db_ingredient::DbIngredient, db_recipe::DbRecipe, db_recipe_step::DbRecipeStep,
        db_recipe_tag::DbRecipeTag,
    },
    modules::recipe::repository::RecipeRepository,
};

use super::{
    dto::{
        dtos::{IngredientDto, RecipeDto, StepDto},
        search::SearchRecipesDto,
    },
    repository::{
        create::types::{CreateDbRecipeParams, CreateRecipeResult},
        get::types::GetRecipeRepositoryResult,
        update::types::UpdateRecipeResult,
    },
};

pub struct RecipeService {
    recipe_repository: RecipeRepository,
    aws_s3_client: Arc<AwsS3Client>,
    openai_client: Arc<OpenAIClient>,
}

impl RecipeService {
    pub fn new(
        repository: RecipeRepository,
        aws_s3_client: Arc<AwsS3Client>,
        openai_client: Arc<OpenAIClient>,
    ) -> Self {
        Self {
            recipe_repository: repository,
            aws_s3_client,
            openai_client,
        }
    }

    pub async fn search_recipes(
        &self,
        dtos: SearchRecipesDto,
    ) -> Result<Vec<GetRecipesResult>, AppError> {
        let recipes_result = self.recipe_repository.search_recipes(dtos).await?;

        let result: Vec<GetRecipesResult> = recipes_result
            .into_iter()
            .map(|recipe_result| {
                let recipe = recipe_result.recipe;
                let image_url = if let Some(image_key) = &recipe.image_key {
                    Some(self.aws_s3_client.get_object_url(image_key))
                } else {
                    None
                };
                GetRecipesResult {
                    recipe,
                    image_url,
                    tags: recipe_result.tags,
                }
            })
            .collect();

        Ok(result)
    }

    pub async fn get_recipes(&self) -> Result<Vec<GetRecipesResult>, AppError> {
        let recipes_result = self.recipe_repository.get_recipes().await?;

        let result: Vec<GetRecipesResult> = recipes_result
            .into_iter()
            .map(|recipe_result| {
                let recipe = recipe_result.recipe;
                let image_url = if let Some(image_key) = &recipe.image_key {
                    Some(self.aws_s3_client.get_object_url(image_key))
                } else {
                    None
                };
                GetRecipesResult {
                    recipe,
                    image_url,
                    tags: recipe_result.tags,
                }
            })
            .collect();

        Ok(result)
    }

    pub async fn get_recipe_by_id(
        &self,
        id: Uuid,
    ) -> Result<
        (
            DbRecipe,
            Option<String>,
            Vec<DbIngredient>,
            Vec<DbRecipeStep>,
            Vec<DbRecipeTag>,
        ),
        AppError,
    > {
        let GetRecipeRepositoryResult(recipe, ingredients, steps, tags) =
            self.recipe_repository.get_recipe_by_id(id).await?;

        let image_url = if let Some(image_key) = &recipe.image_key {
            match self.aws_s3_client.get_object(&image_key).await? {
                Some(_) => {
                    let url = self.aws_s3_client.get_object_url(image_key);
                    Some(url)
                }
                None => None,
            }
        } else {
            None
        };

        Ok((recipe, image_url, ingredients, steps, tags))
    }

    pub async fn create_recipe(
        &self,
        dtos: (RecipeDto, Vec<IngredientDto>, Vec<StepDto>, Vec<Uuid>),
    ) -> Result<CreateRecipeResult, AppError> {
        let (recipe_dto, ingredients, directions, tag_ids) = dtos;

        let recipe = self
            .recipe_repository
            .create_recipe(CreateDbRecipeParams::new(
                recipe_dto,
                ingredients,
                directions,
                tag_ids,
            ))
            .await;

        recipe
    }

    pub async fn update_recipe(
        &self,
        id: Uuid,
        dtos: (RecipeDto, Vec<IngredientDto>, Vec<StepDto>, Vec<Uuid>),
    ) -> Result<UpdateRecipeResult, AppError> {
        let (recipe_dto, ingredients, directions, tag_ids) = dtos;

        let recipe = self
            .recipe_repository
            .update_recipe(
                id,
                CreateDbRecipeParams::new(recipe_dto, ingredients, directions, tag_ids),
            )
            .await?;

        Ok(recipe)
    }

    pub async fn delete_recipe(&self, id: Uuid) -> Result<(), AppError> {
        self.recipe_repository.delete_recipe(id).await
    }
}
