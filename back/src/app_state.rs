use std::sync::Arc;

use crate::{
    client::{aws::AwsS3Client, openai::OpenAIClient},
    modules::recipe::service::RecipeService,
};

#[derive(Clone)]
pub struct AppState {
    pub recipe_service: Arc<RecipeService>,
    pub aws_s3_client: Arc<AwsS3Client>,
    pub openai_client: Arc<OpenAIClient>,
}
