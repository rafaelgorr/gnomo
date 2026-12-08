use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecipeTag {
    Dinner,
    Lunch,
    Breakfast,
    Dessert,
    Snack,
    Healthy,
    QuickAndEasy,
    Vegetarian,
    HighProtein,
    ComfortFood,
}
