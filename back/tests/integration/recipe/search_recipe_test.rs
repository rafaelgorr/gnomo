use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use back::{
    contracts::kitchen::models::SearchRecipesResponse, modules::recipe::dto::dtos::RecipeDto,
};
use sqlx::{Pool, Postgres};
use tower::ServiceExt;

use crate::{
    builders::{
        recipe::RecipeBuilder,
        traits::{TestBuilder, TestPoolConnections},
    },
    common::spawn_app::{SpawnAppResult, TestResult, spawn_app},
};

#[sqlx::test]
async fn search_recipes_by_name(pool: Pool<Postgres>) -> TestResult {
    let SpawnAppResult { app, redis_pool } = spawn_app(&pool).await;

    let test_pools = TestPoolConnections {
        db_pool: pool,
        redis_pool,
    };

    RecipeBuilder::new(RecipeDto {
        name: String::from("Recipe 1"),
        description: Some(String::from("This is a test recipe 1")),
        prep_time: 30,
        cook_time: 30,
    })
    .build(&test_pools)
    .await?;

    RecipeBuilder::new(RecipeDto {
        name: String::from("Recipe 2"),
        description: Some(String::from("This is a test recipe 2")),
        prep_time: 30,
        cook_time: 30,
    })
    .build(&test_pools)
    .await?;

    let (recipe, _, _) = RecipeBuilder::new(RecipeDto {
        name: String::from("Chicken"),
        description: Some(String::from("Chicken recipe")),
        prep_time: 90,
        cook_time: 60,
    })
    .build(&test_pools)
    .await?;

    let request = Request::builder()
        .method(http::Method::GET)
        .uri("/api/kitchen/recipes/search?matcher=icke")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    let response: SearchRecipesResponse = serde_json::from_slice(&body_bytes).unwrap();

    assert!(response.recipes.len() == 1);

    let matched_recipe = response.recipes.first().unwrap();

    assert_eq!(matched_recipe.id, recipe.id.to_string());
    assert_eq!(matched_recipe.name, recipe.name);
    assert_eq!(matched_recipe.description, recipe.description);
    assert_eq!(matched_recipe.prep_time, recipe.prep_time as i64);
    assert_eq!(matched_recipe.cook_time, recipe.cook_time as i64);
    // assert_eq!(matched_recipe.created_at, recipe.created_at);

    Ok(())
}

#[sqlx::test]
async fn search_recipes_by_description(pool: Pool<Postgres>) -> TestResult {
    let SpawnAppResult { app, redis_pool } = spawn_app(&pool).await;

    let test_pools = TestPoolConnections {
        db_pool: pool,
        redis_pool,
    };

    RecipeBuilder::new(RecipeDto {
        name: String::from("Recipe 1"),
        description: Some(String::from("This is a test recipe 1")),
        prep_time: 30,
        cook_time: 30,
    })
    .build(&test_pools)
    .await?;

    let (recipe_1, _, _) = RecipeBuilder::new(RecipeDto {
        name: String::from("Recipe 2"),
        description: Some(String::from("This is a test recipe description")),
        prep_time: 30,
        cook_time: 30,
    })
    .build(&test_pools)
    .await?;

    let (recipe_2, _, _) = RecipeBuilder::new(RecipeDto {
        name: String::from("Recipe"),
        description: Some(String::from("Search for this description")),
        prep_time: 90,
        cook_time: 60,
    })
    .build(&test_pools)
    .await?;

    let request = Request::builder()
        .method(http::Method::GET)
        .uri("/api/kitchen/recipes/search?matcher=scri")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    let response: SearchRecipesResponse = serde_json::from_slice(&body_bytes).unwrap();

    assert!(response.recipes.len() == 2);

    let matched_recipe_1_option = response
        .recipes
        .iter()
        .find(|r| r.id == recipe_1.id.to_string());

    assert!(matched_recipe_1_option.is_some());
    let matched_recipe_1 = matched_recipe_1_option.unwrap();

    assert_eq!(matched_recipe_1.id, recipe_1.id.to_string());
    assert_eq!(matched_recipe_1.name, recipe_1.name);
    assert_eq!(matched_recipe_1.description, recipe_1.description);
    assert_eq!(matched_recipe_1.prep_time, recipe_1.prep_time as i64);
    assert_eq!(matched_recipe_1.cook_time, recipe_1.cook_time as i64);
    // assert_eq!(matched_recipe.created_at, recipe.created_at);

    let matched_recipe_2_option = response
        .recipes
        .iter()
        .find(|r| r.id == recipe_2.id.to_string());
    assert!(matched_recipe_2_option.is_some());
    let matched_recipe_2 = matched_recipe_2_option.unwrap();

    assert_eq!(matched_recipe_2.id, recipe_2.id.to_string());
    assert_eq!(matched_recipe_2.name, recipe_2.name);
    assert_eq!(matched_recipe_2.description, recipe_2.description);
    assert_eq!(matched_recipe_2.prep_time, recipe_2.prep_time as i64);
    assert_eq!(matched_recipe_2.cook_time, recipe_2.cook_time as i64);
    Ok(())
}
