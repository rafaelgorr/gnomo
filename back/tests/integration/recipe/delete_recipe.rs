use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use back::modules::recipe::dto::dtos::RecipeDto;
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
async fn delete_recipe(pool: Pool<Postgres>) -> TestResult {
    let SpawnAppResult { app, redis_pool } = spawn_app(&pool).await;

    let ingredient_description_1 =
        "8 ounces frozen chopped spinach, thawed, or 1 pound ground beef".to_string();
    let ingredient_description_2 = "Salt and freshly ground black pepper, as needed".to_string();

    let step_1_instruction = "Heat 2 tablespoons oil in a large".to_string();
    let step_2_instruction =
        "Heat remaining 2 tablespoons oil in the same skillet over medium-high heat.".to_string();

    let (recipe, _, _) = RecipeBuilder::new(RecipeDto {
        name: String::from("Recipe 1"),
        description: Some(String::from("This is a test recipe")),
        prep_time: 90,
        cook_time: 30,
    })
    .with_ingredient(&ingredient_description_1)
    .with_ingredient(&ingredient_description_2)
    .with_step(&step_1_instruction)
    .with_step(&step_2_instruction)
    .build(&TestPoolConnections {
        db_pool: pool,
        redis_pool,
    })
    .await?;

    let request = Request::builder()
        .method(http::Method::DELETE)
        .uri(format!("/api/kitchen/recipes/{}", recipe.id))
        .body(Body::empty())
        .unwrap();

    let response = app.clone().oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let request = Request::builder()
        .method(http::Method::GET)
        .uri(format!("/api/kitchen/recipes/{}", recipe.id))
        .body(Body::empty())
        .unwrap();

    let response = app.clone().oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    Ok(())
}
