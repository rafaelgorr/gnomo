use axum::{
    Json,
    extract::{Path, Query, State},
};
use uuid::Uuid;

use crate::{
    app_error::AppError,
    app_state::AppState,
    contracts::kitchen::models::{
        GetRecipeResponse, GetRecipesResponse, ListRecipeOutput, RecipeOutput,
        SearchRecipesResponse,
    },
    modules::recipe::{
        dto::{response::RecipeAggragate, search::SearchRecipesDto},
        repository::structs::{GetRecipeRepositoryResult, RepoSearchRecipesParams},
    },
};

pub async fn get_recipes(
    State(state): State<AppState>,
) -> Result<Json<GetRecipesResponse>, AppError> {
    let recipes = state.recipe_service.get_recipes().await?;

    let response: Vec<ListRecipeOutput> = recipes
        .into_iter()
        .map(|recipe| ListRecipeOutput::from(recipe))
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
    let SearchRecipesDto { matcher } = params;
    let recipes = state
        .recipe_service
        .search_recipes(RepoSearchRecipesParams { matcher })
        .await?;

    let response: Vec<ListRecipeOutput> = recipes
        .into_iter()
        .map(|recipe| ListRecipeOutput::from(recipe))
        .collect();

    Ok(Json(SearchRecipesResponse { recipes: response }))
}
