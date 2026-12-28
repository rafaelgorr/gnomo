use axum::{
    Json,
    extract::{Multipart, Path, State},
};
use uuid::Uuid;
use validator::Validate;

use crate::{
    app_error::AppError,
    app_state::AppState,
    contracts::kitchen::models::{
        GenerateRecipeImageResponse, RecipeOutput, UpdateRecipeImageResponse, UpdateRecipeRequest,
        UpdateRecipeResponse,
    },
    modules::recipe::dto::{get::Recipe, update::UpdateRecipeRequestDto},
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
        image_url: None,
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
) -> Result<Json<UpdateRecipeImageResponse>, AppError> {
    let url = state
        .recipe_service
        .upload_recipe_image(recipe_id, multipart)
        .await?;

    Ok(Json(UpdateRecipeImageResponse { url }))
}

pub async fn generate_recipe_image(
    State(state): State<AppState>,
    Path(recipe_id): Path<Uuid>,
) -> Result<Json<GenerateRecipeImageResponse>, AppError> {
    let url = state
        .recipe_service
        .generate_recipe_image(recipe_id)
        .await?;

    Ok(Json(GenerateRecipeImageResponse { url }))
}
