use std::sync::Arc;

use sqlx::{Pool, Postgres};

use crate::{
    client::{aws::AwsS3Client, openai::OpenAIClient},
    modules::recipe::{repository::RecipeRepository, service::RecipeService},
};

pub mod dto;
pub mod handler;
pub mod impls;
pub mod repository;
pub mod routes;
pub mod service;

pub fn create_recipe_module(
    db_pool: &Pool<Postgres>,
    redis_pool: &deadpool_redis::Pool,
    aws_s3_client: Arc<AwsS3Client>,
    openai_client: Arc<OpenAIClient>,
) -> Arc<RecipeService> {
    let recipe_repository = RecipeRepository::new(db_pool, redis_pool);
    let recipe_service = Arc::new(RecipeService::new(
        recipe_repository,
        aws_s3_client,
        openai_client,
    ));

    recipe_service
}
