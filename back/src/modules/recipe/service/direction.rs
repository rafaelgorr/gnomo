use uuid::Uuid;

use crate::{app_error::AppError, models::db_recipe_step::DbRecipeStep};

use super::RecipeService;

impl RecipeService {
    pub async fn get_directions_by_recipes(
        &self,
        recipe_ids: &Vec<Uuid>,
    ) -> Result<Vec<DbRecipeStep>, AppError> {
        let directions = self
            .recipe_repository
            .get_directions_by_recipes(recipe_ids)
            .await;

        directions
    }
}
