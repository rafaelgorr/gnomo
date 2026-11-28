use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use back::{
    contracts::kitchen::models::{GetRecipeResponse, GetRecipesResponse},
    modules::recipe::{
        dto::dtos::{IngredientDto, RecipeDto, StepDto},
        repository::{
            repository::RecipeRepository,
            structs::{GetRecipeRepositoryResult, RepoDbRecipeParams},
        },
    },
};
use redis::{AsyncCommands, RedisError};
use sqlx::{Pool, Postgres};
use tower::ServiceExt;

use crate::common::{redis::spawn_redis_pool, spawn_app::spawn_app};

#[sqlx::test]
async fn get_recipes(pool: Pool<Postgres>) -> sqlx::Result<()> {
    let (redis_pool, _) = spawn_redis_pool().await;
    let app = spawn_app(&pool, &redis_pool).await;

    let recipe_repository = RecipeRepository::new(pool, redis_pool);

    let ingredient_description_1 =
        "8 ounces frozen chopped spinach, thawed, or 1 pound ground beef".to_string();
    let ingredient_description_2 = "Salt and freshly ground black pepper, as needed".to_string();

    let step_1_instruction = "Heat 2 tablespoons oil in a large".to_string();
    let step_2_instruction =
        "Heat remaining 2 tablespoons oil in the same skillet over medium-high heat.".to_string();

    let (recipe, ingredients, directions) = recipe_repository
        .create_recipe(RepoDbRecipeParams::new(
            RecipeDto {
                name: String::from("Recipe 1"),
                description: Some(String::from("This is a test recipe")),
                prep_time: 30,
                cook_time: 30,
            },
            vec![
                IngredientDto {
                    description: ingredient_description_1.clone(),
                },
                IngredientDto {
                    description: ingredient_description_2.clone(),
                },
            ],
            vec![
                StepDto {
                    instruction: step_1_instruction.clone(),
                },
                StepDto {
                    instruction: step_2_instruction.clone(),
                },
            ],
        ))
        .await
        .unwrap();

    let request = Request::builder()
        .method(http::Method::GET)
        .uri("/api/kitchen/recipes")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    let response: GetRecipesResponse = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(response.recipes.len(), 1);
    assert_eq!(response.recipes.first().unwrap().id, recipe.id.to_string());
    assert_eq!(response.recipes.first().unwrap().name, recipe.name);
    assert_eq!(
        response.recipes.first().unwrap().description,
        recipe.description
    );

    assert_eq!(ingredients.len(), 2);

    assert!(
        ingredients
            .iter()
            .any(|ingredient| ingredient.description == ingredient_description_1)
    );
    assert!(
        ingredients
            .iter()
            .any(|ingredient| ingredient.description == ingredient_description_2)
    );

    assert_eq!(directions.len(), 2);

    assert!(
        directions
            .iter()
            .any(|step| step.instruction == step_1_instruction)
    );

    assert!(
        directions
            .iter()
            .any(|step| step.instruction == step_2_instruction)
    );

    Ok(())
}

#[sqlx::test]
async fn get_recipe(pool: Pool<Postgres>) -> Result<(), RedisError> {
    let (redis_pool, _container) = spawn_redis_pool().await;
    let app = spawn_app(&pool, &redis_pool).await;

    let recipe_repository = RecipeRepository::new(pool, redis_pool.clone());

    let ingredient_description_1 =
        "8 ounces frozen chopped spinach, thawed, or 1 pound ground beef".to_string();
    let ingredient_description_2 = "Salt and freshly ground black pepper, as needed".to_string();

    let step_1_instruction = "Heat 2 tablespoons oil in a large".to_string();
    let step_2_instruction =
        "Heat remaining 2 tablespoons oil in the same skillet over medium-high heat.".to_string();

    let (recipe, ingredients, directions) = recipe_repository
        .create_recipe(RepoDbRecipeParams::new(
            RecipeDto {
                name: String::from("Recipe 1"),
                description: Some(String::from("This is a test recipe")),
                prep_time: 30,
                cook_time: 30,
            },
            vec![
                IngredientDto {
                    description: ingredient_description_1.clone(),
                },
                IngredientDto {
                    description: ingredient_description_2.clone(),
                },
            ],
            vec![
                StepDto {
                    instruction: step_1_instruction.clone(),
                },
                StepDto {
                    instruction: step_2_instruction.clone(),
                },
            ],
        ))
        .await
        .unwrap();

    let request = Request::builder()
        .method(http::Method::GET)
        .uri(format!("/api/kitchen/recipes/{}", recipe.id))
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    let response: GetRecipeResponse = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(response.recipe.id, recipe.id.to_string());
    assert_eq!(response.recipe.name, recipe.name);
    assert_eq!(response.recipe.description, recipe.description);

    assert_eq!(ingredients.len(), 2);

    assert!(
        ingredients
            .iter()
            .any(|ingredient| ingredient.description == ingredient_description_1)
    );
    assert!(
        ingredients
            .iter()
            .any(|ingredient| ingredient.description == ingredient_description_2)
    );

    assert_eq!(directions.len(), 2);

    assert!(
        directions
            .iter()
            .any(|step| step.instruction == step_1_instruction)
    );

    assert!(
        directions
            .iter()
            .any(|step| step.instruction == step_2_instruction)
    );

    let mut connection = redis_pool.get().await.unwrap();
    let cache_value: String = connection.get(recipe.id.to_string()).await?;
    let cached_result = serde_json::from_str(&cache_value).unwrap();
    let GetRecipeRepositoryResult(cached_recipe, cached_ingredients, cached_directions) =
        cached_result;

    assert_eq!(cached_recipe.id, recipe.id);
    assert_eq!(cached_recipe.name, recipe.name);
    assert_eq!(cached_recipe.description, recipe.description);

    assert_eq!(cached_ingredients.len(), 2);

    assert!(
        cached_ingredients
            .iter()
            .any(|ingredient| ingredient.description == ingredient_description_1)
    );
    assert!(
        cached_ingredients
            .iter()
            .any(|ingredient| ingredient.description == ingredient_description_2)
    );

    assert_eq!(cached_directions.len(), 2);

    assert!(
        cached_directions
            .iter()
            .any(|step| step.instruction == step_1_instruction)
    );

    assert!(
        cached_directions
            .iter()
            .any(|step| step.instruction == step_2_instruction)
    );

    Ok(())
}
