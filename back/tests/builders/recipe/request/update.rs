use back::{
    app_error::AppError,
    contracts::kitchen::models::{
        RecipeTagCode, UpdateIngredientInput, UpdateRecipeInput, UpdateRecipeRequest,
        UpdateRecipeStepInput,
    },
    modules::recipe::repository::RecipeRepository,
};
use sqlx::{Pool, Postgres};

use crate::builders::traits::TestBuilder;

use super::RecipeRequestBuilder;

impl RecipeRequestBuilder<UpdateRecipeInput, UpdateIngredientInput, UpdateRecipeStepInput> {
    pub fn with_ingredient(mut self, description: &String) -> Self {
        self.ingredients.push(UpdateIngredientInput {
            description: description.clone(),
        });
        self
    }

    pub fn with_step(mut self, instruction: &String) -> Self {
        self.directions.push(UpdateRecipeStepInput {
            instruction: instruction.clone(),
        });
        self
    }

    pub fn with_tags(mut self, mut code: Vec<RecipeTagCode>) -> Self {
        self.tags.append(&mut code);
        self
    }
}

impl TestBuilder<UpdateRecipeInput, UpdateRecipeRequest>
    for RecipeRequestBuilder<UpdateRecipeInput, UpdateIngredientInput, UpdateRecipeStepInput>
{
    fn new(recipe: &UpdateRecipeInput) -> Self {
        Self {
            recipe: recipe.clone(),
            ingredients: vec![],
            directions: vec![],
            tags: vec![],
        }
    }

    async fn build(
        &self,
        db_pool: &Pool<Postgres>,
        redis_pool: &deadpool_redis::Pool,
    ) -> Result<UpdateRecipeRequest, AppError> {
        let recipe_repository = RecipeRepository::new(db_pool, redis_pool);

        let recipe_tags: Vec<back::models::db_recipe_tag::DbRecipeTag> = recipe_repository
            .get_tag_by_codes(&self.tags)
            .await
            .unwrap();

        Ok(UpdateRecipeRequest {
            recipe: UpdateRecipeInput {
                name: self.recipe.name.clone(),
                description: self.recipe.description.clone(),
                prep_time: self.recipe.prep_time as i64,
                cook_time: self.recipe.cook_time as i64,
            },
            ingredients: self
                .ingredients
                .iter()
                .map(|ingredient| UpdateIngredientInput {
                    description: ingredient.description.clone(),
                })
                .collect(),
            directions: self
                .directions
                .iter()
                .map(|step| UpdateRecipeStepInput {
                    instruction: step.instruction.clone(),
                })
                .collect(),
            tag_ids: recipe_tags
                .iter()
                .map(|recipe_tag| recipe_tag.id.to_string())
                .collect(),
        })
    }
}
