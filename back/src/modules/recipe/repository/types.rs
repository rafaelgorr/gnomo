use crate::models::{
    db_ingredient::DbIngredient, db_recipe::DbRecipe, db_recipe_step::DbRecipeStep,
};

pub type CreateRecipeResult = (DbRecipe, Vec<DbIngredient>, Vec<DbRecipeStep>);
