//!
//! Generated from an OAS specification by openapi-model-generator(v0.6.3)
//!

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The template for omitting properties.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateIngredientInput {
    pub description: String,
}

/// The template for omitting properties.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRecipeInput {
    pub name: String,
    pub description: Option<String>,
    pub prep_time: i64,
    pub cook_time: i64,
}

/// CreateRecipeRequest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRecipeRequest {
    pub recipe: CreateRecipeInput,
    pub ingredients: Vec<CreateIngredientInput>,
    pub directions: Vec<CreateRecipeStepInput>,
    pub tag_ids: Vec<Uuid>,
}

/// CreateRecipeResponse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRecipeResponse {
    pub recipe: RecipeOutput,
}

/// The template for omitting properties.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRecipeStepInput {
    pub instruction: String,
}

/// GetRecipeResponse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetRecipeResponse {
    pub recipe: RecipeOutput,
}

/// GetRecipesResponse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetRecipesResponse {
    pub recipes: Vec<ListRecipeOutput>,
}

/// Ingredient
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ingredient {
    pub id: String,
    pub description: String,
}

/// The template for picking properties.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListRecipeOutput {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub prep_time: i64,
    pub cook_time: i64,
    pub created_at: DateTime<Utc>,
}

/// RecipeOutput
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeOutput {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub prep_time: i64,
    pub cook_time: i64,
    pub ingredients: Vec<Ingredient>,
    pub directions: Vec<RecipeStep>,
    pub created_at: DateTime<Utc>,
}

/// RecipeStep
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeStep {
    pub id: String,
    pub instruction: String,
}

/// SearchRecipesResponse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchRecipesResponse {
    pub recipes: Vec<ListRecipeOutput>,
}

/// The template for omitting properties.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateIngredientInput {
    pub description: String,
}

/// The template for omitting properties.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRecipeInput {
    pub name: String,
    pub description: Option<String>,
    pub prep_time: i64,
    pub cook_time: i64,
}

/// UpdateRecipeRequest
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRecipeRequest {
    pub recipe: UpdateRecipeInput,
    pub ingredients: Vec<UpdateIngredientInput>,
    pub directions: Vec<UpdateRecipeStepInput>,
}

/// UpdateRecipeResponse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRecipeResponse {
    pub recipe: RecipeOutput,
}

/// The template for omitting properties.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRecipeStepInput {
    pub instruction: String,
}

/// RecipesCreateRequest
#[derive(Debug, Clone, Serialize)]
pub struct RecipesCreateRequest {
    pub body: CreateRecipeRequest,
}
/// RecipesUpdateRequest
#[derive(Debug, Clone, Serialize)]
pub struct RecipesUpdateRequest {
    pub body: UpdateRecipeRequest,
}
/// The request has succeeded.
#[derive(Debug, Clone, Deserialize)]
pub struct RecipesListResponse200 {
    pub body: GetRecipesResponse,
}
/// The request has succeeded.
#[derive(Debug, Clone, Deserialize)]
pub struct RecipesCreateResponse200 {
    pub body: CreateRecipeResponse,
}
/// The request has succeeded.
#[derive(Debug, Clone, Deserialize)]
pub struct RecipesSearchResponse200 {
    pub body: SearchRecipesResponse,
}
/// The request has succeeded.
#[derive(Debug, Clone, Deserialize)]
pub struct RecipesGetResponse200 {
    pub body: GetRecipeResponse,
}
/// The request has succeeded.
#[derive(Debug, Clone, Deserialize)]
pub struct RecipesUpdateResponse200 {
    pub body: UpdateRecipeResponse,
}
