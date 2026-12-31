use aws_sdk_s3::primitives::ByteStream;
use axum::extract::Multipart;
use uuid::Uuid;

use crate::{
    app_error::AppError, client::aws::AwsS3Client,
    modules::recipe::repository::get::types::GetRecipeRepositoryResult,
    prompts::gnomo_image::get_gnomo_recipe_image_prompt, utils::exe_dir::get_exe_dir,
};

use super::RecipeService;

impl RecipeService {
    pub async fn upload_recipe_image(
        &self,
        id: Uuid,
        mut multipart: Multipart,
    ) -> Result<String, AppError> {
        let field = match multipart.next_field().await {
            Ok(image) => image.unwrap(),
            Err(error) => return Err(AppError::ValidationError(error.to_string())),
        };

        let extension = std::path::Path::new(field.file_name().unwrap_or(""))
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_lowercase())
            .unwrap_or(String::new());

        if !vec!["png", "jpg", "jpeg"].contains(&extension.as_str()) {
            return Err(AppError::ValidationError(format!(
                "Invalid file extensions, expected: png, jpg, jpeg, received: {}",
                extension
            )));
        }

        let body = match field.bytes().await {
            Ok(b) => b,
            Err(error) => return Err(AppError::ValidationError(error.to_string())),
        };

        let byte_stream = ByteStream::from(body);
        let key = AwsS3Client::create_aws_object_key(String::from("recipes"), id, extension);

        self.recipe_repository
            .update_recipe_image_key(id, Some(&key))
            .await?;

        let url = self.aws_s3_client.put_object(&key, byte_stream).await?;

        Ok(url)
    }

    pub async fn generate_recipe_image(&self, recipe_id: Uuid) -> Result<String, AppError> {
        let GetRecipeRepositoryResult(recipe, ..) =
            self.recipe_repository.get_recipe_by_id(recipe_id).await?;

        let gnomo_image_path = match get_exe_dir() {
            Ok(exe_path) => format!("{}/../../assets/gnome.png", exe_path.display()),
            Err(error) => return Err(AppError::AssetNotFound(error.to_string())),
        };

        let generated_image = match self
            .openai_client
            .edit_image(
                get_gnomo_recipe_image_prompt(&recipe.name, recipe.description),
                gnomo_image_path,
            )
            .await
        {
            Ok(png_bytes) => png_bytes,
            Err(error) => return Err(AppError::OpenAIError(error.to_string())),
        };

        let byte_stream = ByteStream::from(generated_image);
        let key = AwsS3Client::create_aws_object_key(
            String::from("recipes"),
            recipe_id,
            String::from("png"),
        );

        self.recipe_repository
            .update_recipe_image_key(recipe_id, Some(&key))
            .await?;

        let url = self.aws_s3_client.put_object(&key, byte_stream).await?;

        Ok(url)
    }

    pub async fn delete_recipe_image(&self, id: Uuid) -> Result<(), AppError> {
        let image_key_option = self.recipe_repository.get_recipe_image_key(id).await?;

        if let Some(image_key) = image_key_option {
            self.aws_s3_client.delete_object(&image_key).await?;
            self.recipe_repository
                .update_recipe_image_key(id, None)
                .await?;
        }

        Ok(())
    }
}
