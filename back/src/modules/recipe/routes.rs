use axum::{
    Router,
    routing::{delete, get, post, put},
};

use crate::app_state::AppState;

use super::handler::{
    delete::delete_recipe,
    get::{get_recipe, get_recipe_tags, get_recipes, search_recipes},
    post::create_recipe,
    put::update_recipe,
};

pub fn router() -> Router<AppState> {
    let api_routes: Router<AppState> = Router::new()
        .route("/kitchen/recipes", get(get_recipes))
        .route("/kitchen/recipes/tags", get(get_recipe_tags))
        .route("/kitchen/recipes/{id}", get(get_recipe))
        .route("/kitchen/recipes/search", get(search_recipes))
        .route("/kitchen/recipes/{id}", put(update_recipe))
        .route("/kitchen/recipes", post(create_recipe))
        .route("/kitchen/recipes/{id}", delete(delete_recipe));

    Router::new().nest("/api", api_routes)
}
