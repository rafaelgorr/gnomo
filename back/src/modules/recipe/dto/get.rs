use std::str::FromStr;

use serde::{
    Deserialize, Serialize,
    de::{
        IntoDeserializer,
        value::{Error as DeError, StrDeserializer},
    },
};

use crate::{
    contracts::kitchen::models::{
        Ingredient, ListRecipeOutput, RecipeOutput, RecipeStep, RecipeTag, RecipeTagCode,
    },
    models::{
        db_ingredient::DbIngredient, db_recipe::DbRecipe, db_recipe_step::DbRecipeStep,
        db_recipe_tag::DbRecipeTag,
    },
};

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
            Err(error) => Err(error.to_string()),
        }
    }
}

impl From<(DbRecipe, Option<String>, Vec<DbRecipeTag>)> for ListRecipeOutput {
    fn from((value, image_url, tags): (DbRecipe, Option<String>, Vec<DbRecipeTag>)) -> Self {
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
            image_url,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Recipe {
    pub recipe: DbRecipe,
    pub image_url: Option<String>,
    pub ingredients: Vec<DbIngredient>,
    pub directions: Vec<DbRecipeStep>,
    pub tags: Vec<DbRecipeTag>,
}

impl From<Recipe> for RecipeOutput {
    fn from(value: Recipe) -> Self {
        Self {
            id: value.recipe.id.to_string(),
            name: value.recipe.name,
            description: value.recipe.description,
            cook_time: value.recipe.cook_time as i64,
            prep_time: value.recipe.prep_time as i64,
            image_url: value.image_url,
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
