use uuid::Uuid;

use crate::{
    models::{
        db_ingredient::DbIngredient, db_recipe::DbRecipe, db_recipe_step::DbRecipeStep,
        db_recipe_tag::DbRecipeTag,
    },
    modules::recipe::dto::dtos::{IngredientDto, RecipeDto, StepDto},
};

pub struct CreateDbRecipeParams {
    pub name: String,
    pub description: Option<String>,
    pub prep_time: i32,
    pub cook_time: i32,
    pub ingredients: Vec<IngredientDto>,
    pub directions: Vec<StepDto>,
    pub tag_ids: Vec<Uuid>,
}

impl CreateDbRecipeParams {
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

pub type CreateRecipeResult = (
    DbRecipe,
    Vec<DbIngredient>,
    Vec<DbRecipeStep>,
    Vec<DbRecipeTag>,
);
