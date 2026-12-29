use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Database error occurred")]
    Database(#[from] sqlx::Error),

    #[error("Redis error occurred")]
    RedisError(String),

    #[error("AWS S3 error occurred")]
    AwsS3Error(String),

    #[error("OpenAI error occurred")]
    OpenAIError(String),

    #[error("Requested resource was not found")]
    NotFound,

    #[error("Asset not found")]
    AssetNotFound(String),

    #[error("Invalid client input: {0}")]
    BadRequest(String),

    #[error("The requested route was not found on this server.")]
    RouteNotFound,

    #[error("The route returned with request validation error.\n {0}")]
    ValidationError(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::Database(err) => {
                // Log the real internal error safely using tracing
                tracing::error!("Database internal error: {:?}", err);

                #[cfg(debug_assertions)]
                let message = err;

                #[cfg(not(debug_assertions))]
                let message = "An internal server error occurred.";

                // Keep the server's internals private from the public API
                (StatusCode::INTERNAL_SERVER_ERROR, message.to_string())
            }
            AppError::RedisError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            AppError::AwsS3Error(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            AppError::OpenAIError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            AppError::AssetNotFound(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            AppError::NotFound => (StatusCode::NOT_FOUND, self.to_string()),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::RouteNotFound => (StatusCode::NOT_FOUND, self.to_string()),
            AppError::ValidationError(msg) => {
                let msg_vec: Vec<&str> = msg.split(':').collect();
                let response_msg = msg_vec.iter().nth(1).unwrap_or(&"").to_string();
                (StatusCode::UNPROCESSABLE_ENTITY, response_msg)
            }
        };

        let body = Json(json!({
            "error": error_message
        }));

        (status, body).into_response()
    }
}

pub async fn fallback_handler() -> Result<(), AppError> {
    Err(AppError::RouteNotFound)
}
