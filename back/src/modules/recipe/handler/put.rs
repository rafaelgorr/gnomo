use axum::{
    Json,
    extract::{Multipart, Path, State},
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    app_error::AppError,
    app_state::AppState,
    client::aws::AWS_S3_BUCKET_NAME,
    contracts::kitchen::models::{
        RecipeOutput, UpdateRecipeRequest, UpdateRecipeResponse, UploadRecipeResponse,
    },
    modules::recipe::dto::{get::Recipe, update::UpdateRecipeRequestDto},
    utils::aws::create_aws_config,
};

pub async fn update_recipe(
    State(state): State<AppState>,
    Path(recipe_id): Path<Uuid>,
    Json(request): Json<UpdateRecipeRequest>,
) -> Result<Json<UpdateRecipeResponse>, AppError> {
    let update_recipe_dto = UpdateRecipeRequestDto::from(request);

    if let Err(error) = update_recipe_dto.validate() {
        return Err(AppError::ValidationError(error.to_string()));
    }

    let UpdateRecipeRequestDto {
        recipe,
        ingredients,
        directions,
        tag_ids,
    } = update_recipe_dto;

    let (recipe, ingredients, directions, tags) = state
        .recipe_service
        .update_recipe(recipe_id, (recipe, ingredients, directions, tag_ids))
        .await?;

    let recipe = RecipeOutput::from(Recipe {
        recipe,
        ingredients,
        directions,
        tags,
    });

    Ok(Json(UpdateRecipeResponse { recipe }))
}

pub async fn upload_recipe_image(
    State(state): State<AppState>,
    Path(recipe_id): Path<Uuid>,
    multipart: Multipart,
) -> Result<Json<UploadRecipeResponse>, AppError> {
    let key = state
        .recipe_service
        .upload_recipe_image(recipe_id, multipart)
        .await?;

    let (_, endpoint_url) = match create_aws_config().await {
        Ok(config) => config,
        Err(error) => return Err(AppError::AwsS3Error(error.to_string())),
    };

    Ok(Json(UploadRecipeResponse {
        url: format!("{}/{}/{}", endpoint_url, AWS_S3_BUCKET_NAME, key),
    }))
}
