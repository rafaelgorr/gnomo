use crate::{app_error::AppError, models::db_recipe_tag::DbRecipeTag};

use super::RecipeService;

impl RecipeService {
    pub async fn get_recipe_tags(&self) -> Result<Vec<DbRecipeTag>, AppError> {
        let recipes = self.recipe_repository.get_recipe_tags().await?;

        Ok(recipes)
    }
}
