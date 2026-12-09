use crate::models::{
    db_ingredient::DbIngredient, db_recipe::DbRecipe, db_recipe_step::DbRecipeStep,
    db_recipe_tag::DbRecipeTag,
};

pub type CreateRecipeResult = (
    DbRecipe,
    Vec<DbIngredient>,
    Vec<DbRecipeStep>,
    Vec<DbRecipeTag>,
);

pub type UpdateRecipeResult = (
    DbRecipe,
    Vec<DbIngredient>,
    Vec<DbRecipeStep>,
    Vec<DbRecipeTag>,
);
