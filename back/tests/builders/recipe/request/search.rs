use back::{
    app_error::AppError, contracts::kitchen::models::RecipeTagCode,
    modules::recipe::repository::RecipeRepository,
};
use sqlx::{Pool, Postgres};

use crate::builders::traits::TestBuilder;

pub struct SearchRecipeQueryBuilder {
    matcher: String,
    tags: Vec<RecipeTagCode>,
}

impl SearchRecipeQueryBuilder {
    pub fn with_matcher(mut self, matcher: &String) -> Self {
        self.matcher = matcher.clone();
        self
    }
    pub fn with_tags(mut self, mut code: Vec<RecipeTagCode>) -> Self {
        self.tags.append(&mut code);
        self
    }
}

impl TestBuilder<(), String> for SearchRecipeQueryBuilder {
    fn new(_: &()) -> Self {
        Self {
            matcher: String::new(),
            tags: vec![],
        }
    }
    async fn build(
        &self,
        db_pool: &Pool<Postgres>,
        redis_pool: &deadpool_redis::Pool,
    ) -> Result<String, AppError> {
        let mut query_params: Vec<String> = vec![];

        if !self.matcher.is_empty() {
            query_params.push(format!("matcher={}", self.matcher.clone()));
        }

        if !self.tags.is_empty() {
            let recipe_repository = RecipeRepository::new(db_pool, redis_pool);

            let recipe_tags: Vec<back::models::db_recipe_tag::DbRecipeTag> = recipe_repository
                .get_tag_by_codes(&self.tags)
                .await
                .unwrap();

            let tag_ids: Vec<String> = recipe_tags
                .iter()
                .map(|tag| format!("tag_ids={}", tag.id.to_string()))
                .collect();

            query_params.push(tag_ids.join("&"));
        }

        Ok(format!(
            "/api/kitchen/recipes/search?{}",
            query_params.join("&")
        ))
    }
}
