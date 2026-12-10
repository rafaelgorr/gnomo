use std::str::FromStr;

use serde::de::IntoDeserializer;
use serde::de::value::{Error as DeError, StrDeserializer};
use serde::{Deserialize, Serialize};

use crate::contracts::kitchen::models::{
    Ingredient, ListRecipeOutput, RecipeOutput, RecipeStep, RecipeTag, RecipeTagCode,
};
use crate::models::db_ingredient::DbIngredient;
use crate::models::db_recipe::DbRecipe;
use crate::models::db_recipe_step::DbRecipeStep;
use crate::models::db_recipe_tag::DbRecipeTag;

impl From<DbIngredient> for Ingredient {
    fn from(value: DbIngredient) -> Self {
        Self {
            id: value.id.to_string(),
            description: value.description,
        }
    }
}

impl From<DbRecipeStep> for RecipeStep {
    fn from(value: DbRecipeStep) -> Self {
        Self {
            id: value.id.to_string(),
            instruction: value.instruction,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct RecipeAggragate {
    pub recipe: DbRecipe,
    pub ingredients: Vec<DbIngredient>,
    pub directions: Vec<DbRecipeStep>,
    pub tags: Vec<DbRecipeTag>,
}

impl FromStr for RecipeTagCode {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let deserializer: StrDeserializer<DeError> = s.into_deserializer();

        match RecipeTagCode::deserialize(deserializer) {
            Ok(RecipeTagCode::Dinner) => Ok(RecipeTagCode::Dinner),
            Ok(RecipeTagCode::Lunch) => Ok(RecipeTagCode::Lunch),
            Ok(RecipeTagCode::Breakfast) => Ok(RecipeTagCode::Breakfast),
            Ok(RecipeTagCode::Dessert) => Ok(RecipeTagCode::Dessert),
            Ok(RecipeTagCode::Snack) => Ok(RecipeTagCode::Snack),
            Ok(RecipeTagCode::Healthy) => Ok(RecipeTagCode::Healthy),
            Ok(RecipeTagCode::QuickAndEasy) => Ok(RecipeTagCode::QuickAndEasy),
            Ok(RecipeTagCode::Vegetarian) => Ok(RecipeTagCode::Vegetarian),
            Ok(RecipeTagCode::HighProtein) => Ok(RecipeTagCode::HighProtein),
            Ok(RecipeTagCode::ComfortFood) => Ok(RecipeTagCode::ComfortFood),
            Err(error) => {
                dbg!("{}", error.to_string());
                Err(error.to_string())
            }
        }
    }
}

impl From<RecipeAggragate> for RecipeOutput {
    fn from(value: RecipeAggragate) -> Self {
        Self {
            id: value.recipe.id.to_string(),
            name: value.recipe.name,
            description: value.recipe.description,
            cook_time: value.recipe.cook_time as i64,
            prep_time: value.recipe.prep_time as i64,
            created_at: value.recipe.created_at.and_utc(),
            tags: value
                .tags
                .iter()
                .map(|tag| {
                    let code: RecipeTagCode = tag.code.parse().unwrap();
                    let recipe_tag = RecipeTag {
                        id: tag.id.to_string(),
                        code,
                        label: tag.label.clone(),
                    };
                    recipe_tag
                })
                .collect(),
            ingredients: value
                .ingredients
                .into_iter()
                .map(|ingredient| Ingredient::from(ingredient))
                .collect(),
            directions: value
                .directions
                .into_iter()
                .map(|step| RecipeStep::from(step))
                .collect(),
        }
    }
}

impl From<(DbRecipe, Vec<DbRecipeTag>)> for ListRecipeOutput {
    fn from((value, tags): (DbRecipe, Vec<DbRecipeTag>)) -> Self {
        Self {
            id: value.id.to_string(),
            name: value.name,
            description: value.description,
            cook_time: value.cook_time as i64,
            prep_time: value.prep_time as i64,
            tags: tags
                .iter()
                .map(|tag| RecipeTag {
                    id: tag.id.to_string(),
                    code: RecipeTagCode::from_str(&tag.code).unwrap(),
                    label: tag.label.clone(),
                })
                .collect(),
            created_at: value.created_at.and_utc(),
        }
    }
}
