use back::modules::recipe::{
    dto::dtos::{IngredientDto, RecipeDto, StepDto},
    repository::{
        repository::RecipeRepository, structs::RepoDbRecipeParams, types::CreateRecipeResult,
    },
};
use sqlx::{Pool, Postgres};

use super::traits::TestBuilder;

pub struct RecipeBuilder {
    recipe: RecipeDto,
    ingredients: Vec<IngredientDto>,
    directions: Vec<StepDto>,
}

impl RecipeBuilder {
    pub fn with_ingredient(mut self, description: &String) -> Self {
        self.ingredients.push(IngredientDto {
            description: description.clone(),
        });
        self
    }

    pub fn with_step(mut self, instruction: &String) -> Self {
        self.directions.push(StepDto {
            instruction: instruction.clone(),
        });
        self
    }
}

impl TestBuilder<RecipeDto, CreateRecipeResult> for RecipeBuilder {
    fn new(recipe: RecipeDto) -> Self {
        Self {
            recipe,
            ingredients: vec![],
            directions: vec![],
        }
    }

    async fn build(
        &self,
        db_pool: &Pool<Postgres>,
        redis_pool: &deadpool_redis::Pool,
    ) -> Result<CreateRecipeResult, sqlx::Error> {
        let recipe_repository = RecipeRepository::new(db_pool, redis_pool);

        let (recipe, ingredients, directions) = recipe_repository
            .create_recipe(RepoDbRecipeParams::new(
                RecipeDto {
                    name: self.recipe.name.clone(),
                    description: self.recipe.description.clone(),
                    prep_time: self.recipe.prep_time.clone(),
                    cook_time: self.recipe.cook_time.clone(),
                },
                self.ingredients
                    .iter()
                    .map(|ingredient| IngredientDto {
                        description: ingredient.description.clone(),
                    })
                    .collect(),
                self.directions
                    .iter()
                    .map(|step| StepDto {
                        instruction: step.instruction.clone(),
                    })
                    .collect(),
            ))
            .await
            .unwrap();

        Ok((recipe, ingredients, directions))
    }
}
