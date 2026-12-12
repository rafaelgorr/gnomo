use back::contracts::kitchen::models::RecipeTagCode;

pub mod create;
pub mod search;
pub mod update;

pub struct RecipeRequestBuilder<R, I, D> {
    recipe: R,
    ingredients: Vec<I>,
    directions: Vec<D>,
    tags: Vec<RecipeTagCode>,
}
