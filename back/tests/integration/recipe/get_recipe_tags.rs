use axum::{
    body::Body,
    http::{self, Request, StatusCode},
};
use back::{
    contracts::kitchen::models::{GetRecipeResponse, GetRecipesResponse},
    modules::recipe::{dto::dtos::RecipeDto, repository::structs::GetRecipeRepositoryResult},
};
use redis::AsyncCommands;
use sqlx::{Pool, Postgres};
use tower::ServiceExt;

use crate::{
    builders::{recipe::RecipeBuilder, traits::TestBuilder},
    common::spawn_app::{SpawnAppResult, TestResult, spawn_app},
};

#[sqlx::test]
async fn get_recipes(pool: Pool<Postgres>) -> TestResult {
    let SpawnAppResult { app, redis_pool } = spawn_app(&pool).await;
}
