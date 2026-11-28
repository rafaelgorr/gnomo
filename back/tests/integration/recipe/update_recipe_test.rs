use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use back::{
    contracts::kitchen::models::{
        UpdateIngredientInput, UpdateRecipeInput, UpdateRecipeRequest, UpdateRecipeResponse,
        UpdateRecipeStepInput,
    },
    modules::recipe::{
        dto::dtos::RecipeDto,
        repository::{repository::RecipeRepository, structs::RepoDbRecipeParams},
    },
};
use sqlx::{Pool, Postgres};
use tower::ServiceExt;

use crate::common::{redis::spawn_redis_pool, spawn_app::spawn_app};

#[sqlx::test]
async fn update_recipe(pool: Pool<Postgres>) -> sqlx::Result<()> {
    let (redis_pool, _) = spawn_redis_pool().await;
    let app = spawn_app(&pool, &redis_pool).await;

    let recipe_repository = RecipeRepository::new(pool, redis_pool.clone());

    let (recipe, _, _) = recipe_repository
        .create_recipe(RepoDbRecipeParams::new(
            RecipeDto {
                name: String::from("Recipe 1"),
                description: Some(String::from("This is a test recipe")),
                prep_time: 60,
                cook_time: 30,
            },
            vec![],
            vec![],
        ))
        .await
        .unwrap();

    let new_recipe = UpdateRecipeInput {
        name: "New recipe".to_string(),
        description: Some("New recipe description".to_string()),
        prep_time: 120,
        cook_time: 90,
    };

    let ingredient_1 = UpdateIngredientInput {
        description: "1/4 cup water".to_string(),
    };

    let ingredient_2 = UpdateIngredientInput {
        description: "1 (16-ounce) container cottage cheese".to_string(),
    };

    let step_1 = UpdateRecipeStepInput {
        instruction: "Heat 2 tablespoons oil in a large".to_string(),
    };
    let step_2 = UpdateRecipeStepInput {
        instruction: "Heat remaining 2 tablespoons oil in the same skillet over medium-high heat."
            .to_string(),
    };

    let payload: Vec<u8> = serde_json::to_vec(&UpdateRecipeRequest {
        recipe: new_recipe.clone(),
        ingredients: vec![ingredient_1, ingredient_2],
        directions: vec![step_1, step_2],
    })
    .unwrap();

    let request = Request::builder()
        .method(http::Method::PUT)
        .uri(format!("/api/kitchen/recipes/{}", recipe.id))
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(payload))
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body_bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();

    let UpdateRecipeResponse { recipe } = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(recipe.name, new_recipe.name);
    assert_eq!(recipe.description, new_recipe.description);
    assert_eq!(recipe.cook_time, new_recipe.cook_time);
    assert_eq!(recipe.prep_time, new_recipe.prep_time);

    Ok(())
}
