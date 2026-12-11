use std::str::FromStr;

use axum::{
    Json,
    extract::{Path, State},
};
use axum_extra::extract::Query;
use uuid::Uuid;

use crate::{
    app_error::AppError,
    app_state::AppState,
    contracts::kitchen::models::{
        GetRecipeResponse, GetRecipeTagsResponse, GetRecipesResponse, ListRecipeOutput,
        RecipeOutput, RecipeTag, RecipeTagCode, SearchRecipesResponse,
    },
    modules::recipe::{
        dto::{response::RecipeAggragate, search::SearchRecipesDto},
        repository::structs::{GetRecipeRepositoryResult, RepoSearchRecipesParams},
    },
};

pub async fn get_recipes(
    State(state): State<AppState>,
) -> Result<Json<GetRecipesResponse>, AppError> {
    let results = state.recipe_service.get_recipes().await?;

    let response: Vec<ListRecipeOutput> = results
        .into_iter()
        .map(|result| ListRecipeOutput::from((result.recipe, result.tags)))
        .collect();

    Ok(Json(GetRecipesResponse { recipes: response }))
}

pub async fn get_recipe(
    State(state): State<AppState>,
    Path(recipe_id): Path<Uuid>,
) -> Result<Json<GetRecipeResponse>, AppError> {
    let GetRecipeRepositoryResult(recipe, ingredients, directions, tags) =
        match state.recipe_service.get_recipe_by_id(recipe_id).await {
            Ok(recipe) => recipe,
            Err(error) => return Err(error),
        };

    let recipe_response = RecipeOutput::from(RecipeAggragate {
        recipe,
        ingredients,
        directions,
        tags,
    });

    Ok(Json(GetRecipeResponse {
        recipe: recipe_response,
    }))
}

pub async fn search_recipes(
    State(state): State<AppState>,
    Query(params): Query<SearchRecipesDto>,
) -> Result<Json<SearchRecipesResponse>, AppError> {
    let SearchRecipesDto { matcher, tag_ids } = params;

    let results = state
        .recipe_service
        .search_recipes(RepoSearchRecipesParams { matcher, tag_ids })
        .await?;

    let response: Vec<ListRecipeOutput> = results
        .into_iter()
        .map(|result| ListRecipeOutput::from((result.recipe, result.tags)))
        .collect();

    Ok(Json(SearchRecipesResponse { recipes: response }))
}

pub async fn get_recipe_tags(
    State(state): State<AppState>,
) -> Result<Json<GetRecipeTagsResponse>, AppError> {
    let recipe_tags = state.recipe_service.get_recipe_tags().await?;

    let tags: Vec<RecipeTag> = recipe_tags
        .into_iter()
        .map(|tag| RecipeTag {
            id: tag.id.to_string(),
            code: RecipeTagCode::from_str(&tag.code).unwrap(),
            label: tag.label,
        })
        .collect();

    Ok(Json(GetRecipeTagsResponse { tags }))
}
