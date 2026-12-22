use axum::http::StatusCode;
use axum_test::TestServer;
use back::{
    contracts::kitchen::models::{RecipeTagCode, SearchRecipesResponse},
    modules::recipe::dto::dtos::RecipeDto,
};
use sqlx::{Pool, Postgres};

use crate::{
    builders::{
        recipe::{SearchRecipeQueryBuilder, TestRecipeBuilder, recipe::TestRecipeBuilderResult},
        traits::TestBuilder,
    },
    common::spawn_app::{SpawnAppResult, TestResult, spawn_app},
};

#[sqlx::test]
async fn search_recipes_by_name(pool: Pool<Postgres>) -> TestResult {
    let SpawnAppResult {
        app, redis_pool, ..
    } = spawn_app(&pool).await;

    TestRecipeBuilder::new(&RecipeDto {
        name: String::from("Recipe 1"),
        description: Some(String::from("This is a test recipe 1")),
        prep_time: 30,
        cook_time: 30,
    })
    .build(&pool, &redis_pool)
    .await?;

    TestRecipeBuilder::new(&RecipeDto {
        name: String::from("Recipe 2"),
        description: Some(String::from("This is a test recipe 2")),
        prep_time: 30,
        cook_time: 30,
    })
    .build(&pool, &redis_pool)
    .await?;

    let TestRecipeBuilderResult { recipe, .. } = TestRecipeBuilder::new(&RecipeDto {
        name: String::from("Chicken"),
        description: Some(String::from("Chicken recipe")),
        prep_time: 90,
        cook_time: 60,
    })
    .with_tags(vec![
        RecipeTagCode::Dinner,
        RecipeTagCode::Healthy,
        RecipeTagCode::QuickAndEasy,
    ])
    .build(&pool, &redis_pool)
    .await?;

    let server = TestServer::new(app.clone());
    let response = server.get("/api/kitchen/recipes/search?matcher=icke").await;

    assert_eq!(response.status_code(), StatusCode::OK);

    let response: SearchRecipesResponse = response.json();

    assert!(response.recipes.len() == 1);

    let matched_recipe = response.recipes.first().unwrap();

    assert_eq!(matched_recipe.id, recipe.id.to_string());
    assert_eq!(matched_recipe.name, recipe.name);
    assert_eq!(matched_recipe.description, recipe.description);
    assert_eq!(matched_recipe.prep_time, recipe.prep_time as i64);
    assert_eq!(matched_recipe.cook_time, recipe.cook_time as i64);
    assert!(matched_recipe.tags.len() == 3);
    let tag_codes: Vec<RecipeTagCode> = matched_recipe
        .tags
        .iter()
        .map(|tag| tag.code.clone())
        .collect();
    assert!(tag_codes.contains(&RecipeTagCode::Dinner));
    assert!(tag_codes.contains(&RecipeTagCode::Healthy));
    assert!(tag_codes.contains(&RecipeTagCode::QuickAndEasy));

    // assert_eq!(matched_recipe.created_at, recipe.created_at);

    Ok(())
}

#[sqlx::test]
async fn search_recipes_by_description(pool: Pool<Postgres>) -> TestResult {
    let SpawnAppResult {
        app, redis_pool, ..
    } = spawn_app(&pool).await;

    TestRecipeBuilder::new(&RecipeDto {
        name: String::from("Recipe 1"),
        description: Some(String::from("This is a test recipe 1")),
        prep_time: 30,
        cook_time: 30,
    })
    .build(&pool, &redis_pool)
    .await?;

    let TestRecipeBuilderResult {
        recipe: recipe_1, ..
    } = TestRecipeBuilder::new(&RecipeDto {
        name: String::from("Recipe 2"),
        description: Some(String::from("This is a test recipe description")),
        prep_time: 30,
        cook_time: 30,
    })
    .with_tags(vec![
        RecipeTagCode::Dinner,
        RecipeTagCode::Healthy,
        RecipeTagCode::QuickAndEasy,
    ])
    .build(&pool, &redis_pool)
    .await?;

    let TestRecipeBuilderResult {
        recipe: recipe_2, ..
    } = TestRecipeBuilder::new(&RecipeDto {
        name: String::from("Recipe"),
        description: Some(String::from("Search for this description")),
        prep_time: 90,
        cook_time: 60,
    })
    .with_tags(vec![
        RecipeTagCode::Vegetarian,
        RecipeTagCode::Dinner,
        RecipeTagCode::Lunch,
    ])
    .build(&pool, &redis_pool)
    .await?;

    let server = TestServer::new(app.clone());
    let response = server.get("/api/kitchen/recipes/search?matcher=scri").await;

    assert_eq!(response.status_code(), StatusCode::OK);

    let response: SearchRecipesResponse = response.json();

    assert_eq!(response.recipes.len(), 2);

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
    assert!(matched_recipe_1.tags.len() == 3);
    let tag_codes: Vec<RecipeTagCode> = matched_recipe_1
        .tags
        .iter()
        .map(|tag| tag.code.clone())
        .collect();
    assert!(tag_codes.contains(&RecipeTagCode::Dinner));
    assert!(tag_codes.contains(&RecipeTagCode::Healthy));
    assert!(tag_codes.contains(&RecipeTagCode::QuickAndEasy));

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

    assert!(matched_recipe_2.tags.len() == 3);
    let tag_codes: Vec<RecipeTagCode> = matched_recipe_2
        .tags
        .iter()
        .map(|tag| tag.code.clone())
        .collect();
    assert!(tag_codes.contains(&RecipeTagCode::Vegetarian));
    assert!(tag_codes.contains(&RecipeTagCode::Dinner));
    assert!(tag_codes.contains(&RecipeTagCode::Lunch));

    Ok(())
}

#[sqlx::test]
async fn search_recipes_by_tag_ids(pool: Pool<Postgres>) -> TestResult {
    let SpawnAppResult {
        app, redis_pool, ..
    } = spawn_app(&pool).await;

    TestRecipeBuilder::new(&RecipeDto {
        name: String::from("Recipe 1"),
        description: Some(String::from("This is a test recipe 1")),
        prep_time: 30,
        cook_time: 30,
    })
    .build(&pool, &redis_pool)
    .await?;

    TestRecipeBuilder::new(&RecipeDto {
        name: String::from("Recipe"),
        description: Some(String::from("Search for this description")),
        prep_time: 90,
        cook_time: 60,
    })
    .with_tags(vec![
        RecipeTagCode::Vegetarian,
        RecipeTagCode::Dessert,
        RecipeTagCode::Lunch,
    ])
    .build(&pool, &redis_pool)
    .await?;

    let TestRecipeBuilderResult { recipe, .. } = TestRecipeBuilder::new(&RecipeDto {
        name: String::from("Recipe 2"),
        description: Some(String::from("This is a test recipe description")),
        prep_time: 30,
        cook_time: 30,
    })
    .with_tags(vec![
        RecipeTagCode::Dinner,
        RecipeTagCode::Healthy,
        RecipeTagCode::QuickAndEasy,
    ])
    .build(&pool, &redis_pool)
    .await?;

    let query: String = SearchRecipeQueryBuilder::new(&())
        .with_tags(vec![RecipeTagCode::Dinner])
        .build(&pool, &redis_pool)
        .await?;

    let server = TestServer::new(app.clone());
    let response = server.get(query.as_str()).await;

    assert_eq!(response.status_code(), StatusCode::OK);

    let response: SearchRecipesResponse = response.json();

    assert_eq!(response.recipes.len(), 1);

    let matched_recipe_1_option = response
        .recipes
        .iter()
        .find(|r| r.id == recipe.id.to_string());

    assert!(matched_recipe_1_option.is_some());
    let matched_recipe_1 = matched_recipe_1_option.unwrap();

    assert_eq!(matched_recipe_1.id, recipe.id.to_string());
    assert_eq!(matched_recipe_1.name, recipe.name);
    assert_eq!(matched_recipe_1.description, recipe.description);
    assert_eq!(matched_recipe_1.prep_time, recipe.prep_time as i64);
    assert_eq!(matched_recipe_1.cook_time, recipe.cook_time as i64);
    assert_eq!(matched_recipe_1.tags.len(), 3);
    let tag_codes: Vec<RecipeTagCode> = matched_recipe_1
        .tags
        .iter()
        .map(|tag| tag.code.clone())
        .collect();
    assert!(tag_codes.contains(&RecipeTagCode::Dinner));
    assert!(tag_codes.contains(&RecipeTagCode::Healthy));
    assert!(tag_codes.contains(&RecipeTagCode::QuickAndEasy));

    Ok(())
}

#[sqlx::test]
async fn search_recipes_by_name_and_tag_ids(pool: Pool<Postgres>) -> TestResult {
    let SpawnAppResult {
        app, redis_pool, ..
    } = spawn_app(&pool).await;

    TestRecipeBuilder::new(&RecipeDto {
        name: String::from("Recipe 1"),
        description: Some(String::from("This is a test recipe 1")),
        prep_time: 30,
        cook_time: 30,
    })
    .build(&pool, &redis_pool)
    .await?;

    TestRecipeBuilder::new(&RecipeDto {
        name: String::from("Recipe"),
        description: Some(String::from("Search for this description")),
        prep_time: 90,
        cook_time: 60,
    })
    .with_tags(vec![
        RecipeTagCode::Dinner,
        RecipeTagCode::Vegetarian,
        RecipeTagCode::Dessert,
        RecipeTagCode::Lunch,
    ])
    .build(&pool, &redis_pool)
    .await?;

    let TestRecipeBuilderResult { recipe, .. } = TestRecipeBuilder::new(&RecipeDto {
        name: String::from("Recipe 2"),
        description: Some(String::from("Accent TÉST")),
        prep_time: 30,
        cook_time: 30,
    })
    .with_tags(vec![
        RecipeTagCode::Dinner,
        RecipeTagCode::Healthy,
        RecipeTagCode::QuickAndEasy,
    ])
    .build(&pool, &redis_pool)
    .await?;

    let query: String = SearchRecipeQueryBuilder::new(&())
        .with_matcher(&String::from("tést"))
        .with_tags(vec![RecipeTagCode::Dinner, RecipeTagCode::Dessert])
        .build(&pool, &redis_pool)
        .await?;

    let server = TestServer::new(app.clone());
    let response = server.get(query.as_str()).await;

    assert_eq!(response.status_code(), StatusCode::OK);

    let response: SearchRecipesResponse = response.json();

    assert_eq!(response.recipes.len(), 1);

    let matched_recipe_1_option = response
        .recipes
        .iter()
        .find(|r| r.id == recipe.id.to_string());

    assert!(matched_recipe_1_option.is_some());
    let matched_recipe_1 = matched_recipe_1_option.unwrap();

    assert_eq!(matched_recipe_1.id, recipe.id.to_string());
    assert_eq!(matched_recipe_1.name, recipe.name);
    assert_eq!(matched_recipe_1.description, recipe.description);
    assert_eq!(matched_recipe_1.prep_time, recipe.prep_time as i64);
    assert_eq!(matched_recipe_1.cook_time, recipe.cook_time as i64);
    assert_eq!(matched_recipe_1.tags.len(), 3);
    let tag_codes: Vec<RecipeTagCode> = matched_recipe_1
        .tags
        .iter()
        .map(|tag| tag.code.clone())
        .collect();
    assert!(tag_codes.contains(&RecipeTagCode::Dinner));
    assert!(tag_codes.contains(&RecipeTagCode::Healthy));
    assert!(tag_codes.contains(&RecipeTagCode::QuickAndEasy));

    Ok(())
}
