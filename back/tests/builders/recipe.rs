use back::{
    contracts::kitchen::models::{
        CreateIngredientInput, CreateRecipeInput, CreateRecipeRequest, CreateRecipeStepInput,
        RecipeTagCode, UpdateIngredientInput, UpdateRecipeInput, UpdateRecipeRequest,
        UpdateRecipeStepInput,
    },
    modules::recipe::{
        dto::dtos::{IngredientDto, RecipeDto, StepDto},
        repository::{
            repository::RecipeRepository, structs::RepoDbRecipeParams, types::CreateRecipeResult,
        },
    },
};
use sqlx::{Pool, Postgres};

use super::traits::TestBuilder;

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
            .create_recipe(RepoDbRecipeParams::new(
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

pub struct RecipeRequestBuilder<R, I, D> {
    recipe: R,
    ingredients: Vec<I>,
    directions: Vec<D>,
    tags: Vec<RecipeTagCode>,
}

impl RecipeRequestBuilder<CreateRecipeInput, CreateIngredientInput, CreateRecipeStepInput> {
    pub fn with_ingredient(mut self, description: &String) -> Self {
        self.ingredients.push(CreateIngredientInput {
            description: description.clone(),
        });
        self
    }

    pub fn with_step(mut self, instruction: &String) -> Self {
        self.directions.push(CreateRecipeStepInput {
            instruction: instruction.clone(),
        });
        self
    }

    pub fn with_tags(mut self, mut code: Vec<RecipeTagCode>) -> Self {
        self.tags.append(&mut code);
        self
    }
}

impl TestBuilder<CreateRecipeInput, CreateRecipeRequest>
    for RecipeRequestBuilder<CreateRecipeInput, CreateIngredientInput, CreateRecipeStepInput>
{
    fn new(recipe: &CreateRecipeInput) -> Self {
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
    ) -> Result<CreateRecipeRequest, sqlx::Error> {
        let recipe_repository = RecipeRepository::new(db_pool, redis_pool);

        let recipe_tags: Vec<back::models::db_recipe_tag::DbRecipeTag> = recipe_repository
            .get_tag_by_codes(&self.tags)
            .await
            .unwrap();

        Ok(CreateRecipeRequest {
            recipe: CreateRecipeInput {
                name: self.recipe.name.clone(),
                description: self.recipe.description.clone(),
                prep_time: self.recipe.prep_time as i64,
                cook_time: self.recipe.cook_time as i64,
            },
            ingredients: self
                .ingredients
                .iter()
                .map(|ingredient| CreateIngredientInput {
                    description: ingredient.description.clone(),
                })
                .collect(),
            directions: self
                .directions
                .iter()
                .map(|step| CreateRecipeStepInput {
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
    ) -> Result<UpdateRecipeRequest, sqlx::Error> {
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
    ) -> Result<String, sqlx::Error> {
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
