use back::{
    contracts::kitchen::models::RecipeTagCode,
    modules::recipe::{
        dto::dtos::{IngredientDto, RecipeDto, StepDto},
        repository::{
            RecipeRepository,
            create::types::{CreateDbRecipeParams, CreateRecipeResult},
        },
    },
};
use sqlx::{Pool, Postgres};

use crate::builders::traits::TestBuilder;

pub struct RecipeBuilder {
    recipe: RecipeDto,
    ingredients: Vec<IngredientDto>,
    directions: Vec<StepDto>,
    tags: Vec<RecipeTagCode>,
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

    pub fn with_tags(mut self, mut code: Vec<RecipeTagCode>) -> Self {
        self.tags.append(&mut code);
        self
    }
}

impl TestBuilder<RecipeDto, CreateRecipeResult> for RecipeBuilder {
    fn new(recipe: &RecipeDto) -> Self {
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
    ) -> Result<CreateRecipeResult, sqlx::Error> {
        let recipe_repository = RecipeRepository::new(db_pool, redis_pool);

        let ingredients = self
            .ingredients
            .iter()
            .map(|ingredient| IngredientDto {
                description: ingredient.description.clone(),
            })
            .collect();

        let directions = self
            .directions
            .iter()
            .map(|step| StepDto {
                instruction: step.instruction.clone(),
            })
            .collect();

        let tags_on_recipes = recipe_repository
            .get_tag_by_codes(&self.tags)
            .await
            .unwrap();

        let tag_ids = tags_on_recipes
            .iter()
            .map(|tag_on_recipe| tag_on_recipe.id)
            .collect();

        let (recipe, ingredients, directions, tags) = recipe_repository
            .create_recipe(CreateDbRecipeParams::new(
                RecipeDto {
                    name: self.recipe.name.clone(),
                    description: self.recipe.description.clone(),
                    prep_time: self.recipe.prep_time.clone(),
                    cook_time: self.recipe.cook_time.clone(),
                },
                ingredients,
                directions,
                tag_ids,
            ))
            .await
            .unwrap();

        Ok((recipe, ingredients, directions, tags))
    }
}
