use axum::http::StatusCode;
use axum_test::TestServer;
use back::contracts::kitchen::models::{
    CreateIngredientInput, CreateRecipeInput, CreateRecipeRequest, CreateRecipeResponse,
    CreateRecipeStepInput, RecipeTagCode,
};
use serde_json::json;
use sqlx::{Pool, Postgres};

use crate::{
    builders::{recipe::RecipeRequestBuilder, traits::TestBuilder},
    common::spawn_app::{SpawnAppResult, TestResult, spawn_app},
};

#[sqlx::test]
async fn create_recipe(pool: Pool<Postgres>) -> TestResult {
    let SpawnAppResult {
        app, redis_pool, ..
    } = spawn_app(&pool).await;

    let recipe_name = "New recipe".to_string();
    let recipe_description = "New recipe description".to_string();

    let ingredient_1 = CreateIngredientInput {
        description: "1/4 cup water".to_string(),
    };

    let ingredient_2 = CreateIngredientInput {
        description: "1 (16-ounce) container cottage cheese".to_string(),
    };

    let step_1 = CreateRecipeStepInput {
        instruction: "Heat 2 tablespoons oil in a large".to_string(),
    };
    let step_2 = CreateRecipeStepInput {
        instruction: "Heat remaining 2 tablespoons oil in the same skillet over medium-high heat."
            .to_string(),
    };

    let payload: CreateRecipeRequest = RecipeRequestBuilder::new(&CreateRecipeInput {
        name: recipe_name.clone(),
        description: Some(recipe_description.clone()),
        prep_time: 30,
        cook_time: 30,
    })
    .with_ingredient(&ingredient_1.description)
    .with_ingredient(&ingredient_2.description)
    .with_step(&step_1.instruction)
    .with_step(&step_2.instruction)
    .with_tags(vec![
        RecipeTagCode::Dinner,
        RecipeTagCode::Healthy,
        RecipeTagCode::QuickAndEasy,
    ])
    .build(&pool, &redis_pool)
    .await
    .unwrap();

    let server = TestServer::new(app.clone());

    let response = server
        .post("/api/kitchen/recipes")
        .json(&json!(payload))
        .await;

    assert_eq!(response.status_code(), StatusCode::OK);

    let CreateRecipeResponse { recipe } = response.json();

    assert_eq!(recipe.name, recipe_name);
    assert_eq!(recipe.description, Some(recipe_description));

    assert_eq!(recipe.ingredients.len(), 2);

    assert!(recipe.ingredients.iter().all(|ingredient| {
        vec![&ingredient_1.description, &ingredient_2.description]
            .contains(&&ingredient.description)
    }));

    assert_eq!(recipe.directions.len(), 2);

    assert!(recipe.directions.iter().all(|step| {
        vec![&step_1.instruction, &step_2.instruction].contains(&&step.instruction)
    }));

    assert!(recipe.tags.len() == 3);
    let tag_codes: Vec<RecipeTagCode> = recipe.tags.iter().map(|tag| tag.code.clone()).collect();
    assert!(tag_codes.contains(&RecipeTagCode::Dinner));
    assert!(tag_codes.contains(&RecipeTagCode::Healthy));
    assert!(tag_codes.contains(&RecipeTagCode::QuickAndEasy));

    Ok(())
}
