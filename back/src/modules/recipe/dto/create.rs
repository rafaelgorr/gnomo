use uuid::Uuid;
use validator::Validate;

use crate::contracts::kitchen::models::CreateRecipeRequest;

use super::dtos::{IngredientDto, RecipeDto, StepDto};

#[derive(Validate)]
pub struct CreateRecipeRequestDto {
    #[validate(nested)]
    pub recipe: RecipeDto,
    #[validate(nested)]
    pub ingredients: Vec<IngredientDto>,
    #[validate(nested)]
    pub directions: Vec<StepDto>,
    #[validate(length(
        min = 0,
        max = 100,
        message = "O número máximo de tags em uma receita é de 100.",
    ))]
    pub tag_ids: Vec<Uuid>,
}

impl From<CreateRecipeRequest> for CreateRecipeRequestDto {
    fn from(value: CreateRecipeRequest) -> Self {
        let mut tag_ids: Vec<Uuid> = vec![];

        for id in value.tag_ids.iter() {
            if let Ok(tag_id) = Uuid::parse_str(id) {
                tag_ids.push(tag_id);
            } else {
                panic!("Must be a valid UUID");
            }
        }

        Self {
            recipe: RecipeDto {
                name: value.recipe.name,
                description: value.recipe.description,
                cook_time: value.recipe.cook_time as i32,
                prep_time: value.recipe.prep_time as i32,
            },
            tag_ids,
            ingredients: value
                .ingredients
                .iter()
                .map(|ingredient| IngredientDto {
                    description: ingredient.description.clone(),
                })
                .collect(),
            directions: value
                .directions
                .iter()
                .map(|step| StepDto {
                    instruction: step.instruction.clone(),
                })
                .collect(),
        }
    }
}
