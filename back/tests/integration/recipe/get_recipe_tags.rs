use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use back::contracts::kitchen::models::{GetRecipeTagsResponse, RecipeTagCode};
use sqlx::{Pool, Postgres};
use tower::ServiceExt;

use crate::common::spawn_app::{SpawnAppResult, TestResult, spawn_app};

#[sqlx::test]
async fn get_recipe_tags(pool: Pool<Postgres>) -> TestResult {
    let SpawnAppResult { app, .. } = spawn_app(&pool).await;

    let request = Request::builder()
        .method(http::Method::GET)
        .uri("/api/kitchen/recipes/tags")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    let response: GetRecipeTagsResponse = serde_json::from_slice(&body_bytes).unwrap();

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
