use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    models::{
        db_ingredient::DbIngredient, db_recipe::DbRecipe, db_recipe_step::DbRecipeStep,
        db_recipe_tag::DbRecipeTag,
    },
    modules::recipe::dto::dtos::{IngredientDto, RecipeDto, StepDto},
};

#[derive(Debug)]
pub struct SearchDbRecipesResult {
    pub recipe: DbRecipe,
    pub tags: Vec<DbRecipeTag>,
}

#[derive(Debug)]
pub struct GetDbRecipesResult {
    pub recipe: DbRecipe,
    pub tags: Vec<DbRecipeTag>,
}

pub struct GetDbRecipe {
    pub recipe: DbRecipe,
    pub ingredients: Vec<DbIngredient>,
    pub directions: Vec<DbRecipeStep>,
}

pub struct RepoDbRecipeParams {
    pub name: String,
    pub description: Option<String>,
    pub prep_time: i32,
    pub cook_time: i32,
    pub ingredients: Vec<IngredientDto>,
    pub directions: Vec<StepDto>,
    pub tag_ids: Vec<Uuid>,
}

impl RepoDbRecipeParams {
    pub fn new(
        recipe: RecipeDto,
        ingredients: Vec<IngredientDto>,
        directions: Vec<StepDto>,
        tag_ids: Vec<Uuid>,
    ) -> Self {
        let RecipeDto {
            name,
            description,
            prep_time,
            cook_time,
        } = recipe;
        Self {
            name,
            description,
            prep_time,
            cook_time,
            ingredients,
            directions,
            tag_ids,
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GetRecipeRepositoryResult(
    pub DbRecipe,
    pub Vec<DbIngredient>,
    pub Vec<DbRecipeStep>,
    pub Vec<DbRecipeTag>,
);

pub struct RepoSearchRecipesParams {
    pub matcher: Option<String>,
    pub tag_ids: Option<Vec<String>>,
}
