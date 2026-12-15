use serde::{Deserialize, Serialize};

use crate::models::{
    db_ingredient::DbIngredient, db_recipe::DbRecipe, db_recipe_step::DbRecipeStep,
    db_recipe_tag::DbRecipeTag,
};

#[derive(Debug)]
pub struct GetDbRecipesResult {
    pub recipe: DbRecipe,
    pub tags: Vec<DbRecipeTag>,
}

#[derive(Debug)]
pub struct SearchDbRecipesResult {
    pub recipe: DbRecipe,
    pub tags: Vec<DbRecipeTag>,
}

pub struct GetDbRecipe {
    pub recipe: DbRecipe,
    pub ingredients: Vec<DbIngredient>,
    pub directions: Vec<DbRecipeStep>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct GetRecipeRepositoryResult(
    pub DbRecipe,
    pub Vec<DbIngredient>,
    pub Vec<DbRecipeStep>,
    pub Vec<DbRecipeTag>,
);
