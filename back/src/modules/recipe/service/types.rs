use crate::models::{db_recipe::DbRecipe, db_recipe_tag::DbRecipeTag};

#[derive(Debug)]
pub struct GetRecipesResult {
    pub recipe: DbRecipe,
    pub image_url: Option<String>,
    pub tags: Vec<DbRecipeTag>,
}
