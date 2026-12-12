use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use back::{
    contracts::kitchen::models::{
        RecipeTagCode, UpdateIngredientInput, UpdateRecipeInput, UpdateRecipeRequest,
        UpdateRecipeResponse, UpdateRecipeStepInput,
    },
    modules::recipe::dto::dtos::RecipeDto,
};
use sqlx::{Pool, Postgres};
use tower::ServiceExt;

use crate::{
    builders::{
        recipe::{RecipeBuilder, RecipeRequestBuilder},
        traits::TestBuilder,
    },
    common::spawn_app::{SpawnAppResult, TestResult, spawn_app},
};

#[sqlx::test]
async fn update_recipe(pool: Pool<Postgres>) -> TestResult {
    let SpawnAppResult { app, redis_pool } = spawn_app(&pool).await;

    let (recipe, _, _, _) = RecipeBuilder::new(&RecipeDto {
        name: String::from("Recipe 1"),
        description: Some(String::from("This is a test recipe")),
        prep_time: 60,
        cook_time: 30,
    })
    .build(&pool, &redis_pool)
    .await?;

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

    let payload: UpdateRecipeRequest = RecipeRequestBuilder::new(&new_recipe)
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

    let body: Vec<u8> = serde_json::to_vec(&payload).unwrap();

    let request = Request::builder()
        .method(http::Method::PUT)
        .uri(format!("/api/kitchen/recipes/{}", recipe.id))
        .header(http::header::CONTENT_TYPE, "application/json")
        .body(Body::from(body))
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
