use axum::{
    Router,
    extract::DefaultBodyLimit,
    routing::{delete, get, post, put},
};

use crate::app_state::AppState;

use super::handler::{
    delete::{delete_recipe, delete_recipe_image},
    get::{get_recipe, get_recipe_tags, get_recipes, search_recipes},
    post::create_recipe,
    put::{generate_recipe_image, update_recipe, upload_recipe_image},
};

const MAX_FILE_SIZE: usize = 3 * 1024 * 1024; // 3 MB

pub fn router() -> Router<AppState> {
    let api_routes: Router<AppState> = Router::new()
        .route("/kitchen/recipes", get(get_recipes))
        .route("/kitchen/recipes/tags", get(get_recipe_tags))
        .route("/kitchen/recipes/{id}", get(get_recipe))
        .route("/kitchen/recipes/search", get(search_recipes))
        .route("/kitchen/recipes/{id}", put(update_recipe))
        .route("/kitchen/recipes", post(create_recipe))
        .route(
            "/kitchen/recipes/{id}/image/generate",
            put(generate_recipe_image),
        )
        .route("/kitchen/recipes/{id}/image", put(upload_recipe_image))
        .route("/kitchen/recipes/{id}/image", delete(delete_recipe_image))
        .route("/kitchen/recipes/{id}", delete(delete_recipe))
        .layer(DefaultBodyLimit::max(MAX_FILE_SIZE));

    Router::new().nest("/api", api_routes)
}
