use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    app_error::AppError,
    models::db_ingredient::DbIngredient,
    modules::recipe::{dto::dtos::IngredientDto, repository::RecipeRepository},
};

impl RecipeRepository {
    pub async fn create_ingredients_on_recipe(
        &self,
        recipe_id: Uuid,
        ingredients: Vec<IngredientDto>,
        tx: &mut Transaction<'_, Postgres>,
    ) -> Result<Vec<DbIngredient>, AppError> {
        let mut query_builder: sqlx::QueryBuilder<sqlx::Postgres> =
            sqlx::QueryBuilder::new(" INSERT INTO kitchen.db_ingredient (description, recipe_id) ");

        query_builder.push_values(ingredients, |mut b, ingredient| {
            b.push_bind(ingredient.description).push_bind(recipe_id);
        });

        query_builder.push(" RETURNING id, description, recipe_id");

        let query = query_builder.build_query_as::<DbIngredient>();

        match query.fetch_all(&mut **tx).await {
            Ok(ingredients) => Ok(ingredients),
            Err(error) => Err(AppError::Database(error)),
        }
    }
}
