use std::collections::HashSet;

use axum::http::StatusCode;
use axum_test::TestServer;
use back::{
    contracts::kitchen::models::{GetRecipeResponse, GetRecipesResponse, RecipeTagCode},
    modules::recipe::{dto::dtos::RecipeDto, repository::get::types::GetRecipeRepositoryResult},
};
use redis::AsyncCommands;
use sqlx::{Pool, Postgres};

use crate::{
    builders::{
        recipe::{TestRecipeBuilder, recipe::TestRecipeBuilderResult},
        traits::TestBuilder,
    },
    common::spawn_app::{SpawnAppResult, TestResult, spawn_app},
};

#[sqlx::test]
async fn get_recipes(pool: Pool<Postgres>) -> TestResult {
    let SpawnAppResult {
        app, redis_pool, ..
    } = spawn_app(&pool).await;

    let recipe_image_key = "test-recipe-image-key".to_string();

    let TestRecipeBuilderResult {
        recipe: recipe_1,
        tags: tags_1,
        ..
    } = TestRecipeBuilder::new(&RecipeDto {
        name: String::from("Recipe 1"),
        description: Some(String::from("This is a test recipe")),
        prep_time: 60,
        cook_time: 30,
    })
    .with_image_key(&recipe_image_key)
    .with_tags(vec![
        RecipeTagCode::Dinner,
        RecipeTagCode::Healthy,
        RecipeTagCode::QuickAndEasy,
    ])
    .build(&pool, &redis_pool)
    .await?;

    let TestRecipeBuilderResult {
        recipe: recipe_2,
        tags: tags_2,
        ..
    } = TestRecipeBuilder::new(&RecipeDto {
        name: String::from("Recipe 2"),
        description: Some(String::from("This is a test recipe 2")),
        prep_time: 120,
        cook_time: 150,
    })
    .with_tags(vec![RecipeTagCode::ComfortFood, RecipeTagCode::HighProtein])
    .build(&pool, &redis_pool)
    .await?;

    let server = TestServer::new(app.clone());
    let response = server.get("/api/kitchen/recipes").await;

    assert_eq!(response.status_code(), StatusCode::OK);

    let response: GetRecipesResponse = response.json();

    assert_eq!(response.recipes.len(), 2);
    let recipe_option = response
        .recipes
        .iter()
        .find(|recipe| recipe.id == recipe_1.id.to_string());
    assert!(recipe_option.is_some());
    let recipe = recipe_option.unwrap();
    assert_eq!(recipe.id, recipe.id.to_string());
    assert_eq!(recipe.name, recipe.name);
    assert_eq!(recipe.description, recipe.description);
    assert!(recipe.image_url.is_some());
    let recipe_image_url = recipe.image_url.clone().unwrap();
    assert!(recipe_image_url.contains(&recipe_image_key));

    assert_eq!(recipe.tags.len(), tags_1.len());
    let tag_codes: Vec<RecipeTagCode> = recipe.tags.iter().map(|tag| tag.code.clone()).collect();
    assert!(tag_codes.contains(&RecipeTagCode::Dinner));
    assert!(tag_codes.contains(&RecipeTagCode::Healthy));
    assert!(tag_codes.contains(&RecipeTagCode::QuickAndEasy));

    let recipe_option = response
        .recipes
        .iter()
        .find(|recipe| recipe.id == recipe_2.id.to_string());
    assert!(recipe_option.is_some());
    let recipe = recipe_option.unwrap();
    assert_eq!(recipe.id, recipe.id.to_string());
    assert_eq!(recipe.name, recipe.name);
    assert_eq!(recipe.description, recipe.description);
    assert!(recipe.image_url.is_none());

    assert_eq!(recipe.tags.len(), tags_2.len());
    let tag_codes: Vec<RecipeTagCode> = recipe.tags.iter().map(|tag| tag.code.clone()).collect();
    assert!(tag_codes.contains(&RecipeTagCode::ComfortFood));
    assert!(tag_codes.contains(&RecipeTagCode::HighProtein));

    Ok(())
}

#[sqlx::test]
async fn get_recipe(pool: Pool<Postgres>) -> TestResult {
    let SpawnAppResult {
        app, redis_pool, ..
    } = spawn_app(&pool).await;

    let ingredient_description_1 =
        "8 ounces frozen chopped spinach, thawed, or 1 pound ground beef".to_string();
    let ingredient_description_2 = "Salt and freshly ground black pepper, as needed".to_string();

    let step_1_instruction = "Heat 2 tablespoons oil in a large".to_string();
    let step_2_instruction =
        "Heat remaining 2 tablespoons oil in the same skillet over medium-high heat.".to_string();

    let TestRecipeBuilderResult {
        recipe,
        ingredients,
        directions,
        ..
    } = TestRecipeBuilder::new(&RecipeDto {
        name: String::from("Recipe 1"),
        description: Some(String::from("This is a test recipe")),
        prep_time: 30,
        cook_time: 30,
    })
    .with_ingredient(&ingredient_description_1)
    .with_ingredient(&ingredient_description_2)
    .with_step(&step_1_instruction)
    .with_step(&step_2_instruction)
    .build(&pool, &redis_pool)
    .await?;

    let server = TestServer::new(app.clone());
    let response = server
        .get(format!("/api/kitchen/recipes/{}", recipe.id).as_str())
        .await;

    assert_eq!(response.status_code(), StatusCode::OK);

    let response: GetRecipeResponse = response.json();

    assert_eq!(response.recipe.id, recipe.id.to_string());
    assert_eq!(response.recipe.name, recipe.name);
    assert_eq!(response.recipe.description, recipe.description);

    assert_eq!(ingredients.len(), 2);

    let ingredient_descriptions_set: HashSet<String> = ingredients
        .into_iter()
        .map(|ingredient| ingredient.description)
        .collect();

    assert!(
        ingredient_descriptions_set
            .get(&ingredient_description_1)
            .is_some()
    );
    assert!(
        ingredient_descriptions_set
            .get(&ingredient_description_2)
            .is_some()
    );

    assert_eq!(directions.len(), 2);

    let directions_instructions_set: HashSet<String> = directions
        .into_iter()
        .map(|ingredient| ingredient.instruction)
        .collect();

    assert!(
        directions_instructions_set
            .get(&step_1_instruction)
            .is_some()
    );
    assert!(
        directions_instructions_set
            .get(&step_2_instruction)
            .is_some()
    );

    let mut connection = redis_pool.get().await.unwrap();
    let cache_value: String = connection.get(recipe.id.to_string()).await?;
    let cached_result = serde_json::from_str(&cache_value).unwrap();
    let GetRecipeRepositoryResult(cached_recipe, cached_ingredients, cached_directions, _) =
        cached_result;

    assert_eq!(cached_recipe.id, recipe.id);
    assert_eq!(cached_recipe.name, recipe.name);
    assert_eq!(cached_recipe.description, recipe.description);

    assert_eq!(cached_ingredients.len(), 2);

    let cached_ingredient_descriptions_set: HashSet<String> = cached_ingredients
        .into_iter()
        .map(|ingredient| ingredient.description)
        .collect();

    assert!(
        cached_ingredient_descriptions_set
            .get(&ingredient_description_1)
            .is_some()
    );
    assert!(
        cached_ingredient_descriptions_set
            .get(&ingredient_description_2)
            .is_some()
    );

    assert_eq!(cached_directions.len(), 2);

    let cached_directions_instructions_set: HashSet<String> = cached_directions
        .into_iter()
        .map(|ingredient| ingredient.instruction)
        .collect();

    assert!(
        cached_directions_instructions_set
            .get(&step_1_instruction)
            .is_some()
    );
    assert!(
        cached_directions_instructions_set
            .get(&step_2_instruction)
            .is_some()
    );

    Ok(())
}
