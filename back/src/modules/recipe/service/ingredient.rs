use uuid::Uuid;

use crate::{app_error::AppError, models::db_ingredient::DbIngredient};

use super::RecipeService;

impl RecipeService {
    pub async fn get_ingredients_by_recipes(
        &self,
        recipe_ids: &Vec<Uuid>,
    ) -> Result<Vec<DbIngredient>, AppError> {
        let ingredients = self
            .recipe_repository
            .get_ingredients_by_recipes(recipe_ids)
            .await;

        ingredients
    }
}
