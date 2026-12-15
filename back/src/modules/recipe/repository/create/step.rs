use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::{
    app_error::AppError,
    models::db_recipe_step::DbRecipeStep,
    modules::recipe::{dto::dtos::StepDto, repository::RecipeRepository},
};

impl RecipeRepository {
    pub async fn create_steps_on_recipe(
        &self,
        recipe_id: Uuid,
        directions: Vec<StepDto>,
        tx: &mut Transaction<'_, Postgres>,
    ) -> Result<Vec<DbRecipeStep>, AppError> {
        let mut query_builder: sqlx::QueryBuilder<sqlx::Postgres> = sqlx::QueryBuilder::new(
            " INSERT INTO kitchen.db_recipe_step (instruction, recipe_id) ",
        );

        query_builder.push_values(directions, |mut b, step| {
            b.push_bind(step.instruction).push_bind(recipe_id);
        });

        query_builder.push(" RETURNING id, instruction, recipe_id");

        let query = query_builder.build_query_as::<DbRecipeStep>();

        match query.fetch_all(&mut **tx).await {
            Ok(directions) => Ok(directions),
            Err(error) => Err(AppError::Database(error)),
        }
    }
}
