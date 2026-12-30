//!
//! Generated from an OAS specification by openapi-model-generator(v0.6.3)
//!

use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};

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
    pub tag_ids: Vec<String>,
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

/// GenerateRecipeImageResponse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateRecipeImageResponse {
    pub url: String,
}

/// GetRecipeResponse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetRecipeResponse {
    pub recipe: RecipeOutput,
}

/// GetRecipeTagsResponse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetRecipeTagsResponse {
    pub tags: Vec<RecipeTag>,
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
    pub image_url: Option<String>,
    pub tags: Vec<RecipeTag>,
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
    pub image_url: Option<String>,
    pub ingredients: Vec<Ingredient>,
    pub directions: Vec<RecipeStep>,
    pub tags: Vec<RecipeTag>,
    pub created_at: DateTime<Utc>,
}

/// RecipeStep
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeStep {
    pub id: String,
    pub instruction: String,
}

/// RecipeTag
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeTag {
    pub id: String,
    pub code: RecipeTagCode,
    pub label: String,
}

/// RecipeTagCode
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RecipeTagCode {
    #[serde(rename = "dinner")]
    Dinner,
    #[serde(rename = "lunch")]
    Lunch,
    #[serde(rename = "breakfast")]
    Breakfast,
    #[serde(rename = "dessert")]
    Dessert,
    #[serde(rename = "snack")]
    Snack,
    #[serde(rename = "healthy")]
    Healthy,
    #[serde(rename = "quick_and_easy")]
    QuickAndEasy,
    #[serde(rename = "vegetarian")]
    Vegetarian,
    #[serde(rename = "high_protein")]
    HighProtein,
    #[serde(rename = "comfort_food")]
    ComfortFood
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

/// UpdateRecipeImageResponse
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRecipeImageResponse {
    pub url: String,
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
    pub tag_ids: Vec<String>,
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

/// RecipesUploadImageRequestBody
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipesUploadImageRequestBody {
    pub file: serde_json::Value,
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
/// RecipesUploadImageRequest
#[derive(Debug, Clone, Serialize)]
pub struct RecipesUploadImageRequest {
    pub body: RecipesUploadImageRequestBody,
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
pub struct RecipesListTagsResponse200 {
    pub body: GetRecipeTagsResponse,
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
/// The request has succeeded.
#[derive(Debug, Clone, Deserialize)]
pub struct RecipesUploadImageResponse200 {
    pub body: UpdateRecipeImageResponse,
}
/// The request has succeeded.
#[derive(Debug, Clone, Deserialize)]
pub struct RecipesGenerateRecipeImageResponse200 {
    pub body: GenerateRecipeImageResponse,
}