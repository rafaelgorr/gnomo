use axum::http::StatusCode;
use axum_test::TestServer;
use back::contracts::kitchen::models::{GetRecipeTagsResponse, RecipeTagCode};
use sqlx::{Pool, Postgres};

use crate::common::spawn_app::{SpawnAppResult, TestResult, spawn_app};

#[sqlx::test]
async fn get_recipe_tags(pool: Pool<Postgres>) -> TestResult {
    let SpawnAppResult { app, .. } = spawn_app(&pool).await;

    let server = TestServer::new(app.clone());
    let response = server.get("/api/kitchen/recipes/tags").await;

    assert_eq!(response.status_code(), StatusCode::OK);

    let response: GetRecipeTagsResponse = response.json();

    assert!(response.tags.iter().all(|tag| {
        match tag.code {
            RecipeTagCode::Dinner => true,
            RecipeTagCode::Lunch => true,
            RecipeTagCode::Breakfast => true,
            RecipeTagCode::Dessert => true,
            RecipeTagCode::Snack => true,
            RecipeTagCode::Healthy => true,
            RecipeTagCode::QuickAndEasy => true,
            RecipeTagCode::Vegetarian => true,
            RecipeTagCode::HighProtein => true,
            RecipeTagCode::ComfortFood => true,
        }
    }));

    Ok(())
}
