use std::sync::Arc;

use aws_sdk_s3::primitives::ByteStream;
use axum::extract::Multipart;
use uuid::Uuid;

use crate::{
    app_error::AppError,
    client::aws::AwsS3Client,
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
        get::types::{GetDbRecipesResult, GetRecipeRepositoryResult, SearchDbRecipesResult},
        update::types::UpdateRecipeResult,
    },
};

pub struct RecipeService {
    recipe_repository: RecipeRepository,
    aws_s3_client: Arc<AwsS3Client>,
}

impl RecipeService {
    pub fn new(repository: RecipeRepository, aws_s3_client: Arc<AwsS3Client>) -> Self {
        Self {
            recipe_repository: repository,
            aws_s3_client,
        }
    }

    pub async fn get_ingredients_by_recipes(
        &self,
        recipe_ids: &Vec<Uuid>,
    ) -> Result<Vec<DbIngredient>, AppError> {
        let ingredients = self
            .recipe_repository
            .get_ingredients_by_recipes(recipe_ids)
            .await;

        ingredients
    }

    pub async fn get_directions_by_recipes(
        &self,
        recipe_ids: &Vec<Uuid>,
    ) -> Result<Vec<DbRecipeStep>, AppError> {
        let directions = self
            .recipe_repository
            .get_directions_by_recipes(recipe_ids)
            .await;

        directions
    }

    pub async fn search_recipes(
        &self,
        dtos: SearchRecipesDto,
    ) -> Result<Vec<SearchDbRecipesResult>, AppError> {
        let recipes = self.recipe_repository.search_recipes(dtos).await?;

        Ok(recipes)
    }

    pub async fn get_recipes(&self) -> Result<Vec<GetDbRecipesResult>, AppError> {
        let recipes = self.recipe_repository.get_recipes().await?;

        Ok(recipes)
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
                    let url = self.aws_s3_client.get_object_url(image_key).await?;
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

    pub async fn upload_recipe_image(
        &self,
        id: Uuid,
        mut multipart: Multipart,
    ) -> Result<String, AppError> {
        let field = match multipart.next_field().await {
            Ok(image) => image.unwrap(),
            Err(error) => return Err(AppError::ValidationError(error.to_string())),
        };

        let extension = std::path::Path::new(field.file_name().unwrap_or(""))
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_lowercase())
            .unwrap_or(String::new());

        if !vec!["png", "jpg", "jpeg"].contains(&extension.as_str()) {
            return Err(AppError::ValidationError(format!(
                "Invalid file extensions, expected: png, jpg, jpeg, received: {}",
                extension
            )));
        }

        let body = match field.bytes().await {
            Ok(b) => b,
            Err(error) => return Err(AppError::ValidationError(error.to_string())),
        };

        let byte_stream = ByteStream::from(body);
        let key = AwsS3Client::create_aws_object_key(String::from("recipes"), id, extension);

        self.recipe_repository
            .update_recipe_image_key(id, Some(&key))
            .await?;

        let url = self.aws_s3_client.put_object(&key, byte_stream).await?;

        Ok(url)
    }

    pub async fn delete_recipe(&self, id: Uuid) -> Result<(), AppError> {
        self.recipe_repository.delete_recipe(id).await
    }

    pub async fn delete_recipe_image(&self, id: Uuid) -> Result<(), AppError> {
        let image_key_option = self.recipe_repository.get_recipe_image_key(id).await?;

        if let Some(image_key) = image_key_option {
            self.aws_s3_client.delete_object(&image_key).await?;
            self.recipe_repository
                .update_recipe_image_key(id, None)
                .await?;
        }

        Ok(())
    }

    pub async fn get_recipe_tags(&self) -> Result<Vec<DbRecipeTag>, AppError> {
        let recipes = self.recipe_repository.get_recipe_tags().await?;

        Ok(recipes)
    }
}
