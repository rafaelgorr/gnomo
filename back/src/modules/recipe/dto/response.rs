use crate::contracts::kitchen::models::{Ingredient, RecipeStep};
use crate::models::db_ingredient::DbIngredient;
use crate::models::db_recipe_step::DbRecipeStep;

impl From<DbIngredient> for Ingredient {
    fn from(value: DbIngredient) -> Self {
        Self {
            id: value.id.to_string(),
            description: value.description,
        }
    }
}

impl From<DbRecipeStep> for RecipeStep {
    fn from(value: DbRecipeStep) -> Self {
        Self {
            id: value.id.to_string(),
            instruction: value.instruction,
        }
    }
}
