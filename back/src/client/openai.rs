use std::{env, error::Error};

use async_openai::{
    Client,
    config::OpenAIConfig,
    types::images::{
        CreateImageEditRequestArgs, Image, ImageModel, ImageOutputFormat, ImageQuality, ImageSize,
    },
};

use base64::{Engine as _, engine::general_purpose::STANDARD};

pub struct OpenAIClient {
    pub client: Client<OpenAIConfig>,
}

impl OpenAIClient {
    pub fn new() -> Self {
        let openai_api_key = env::var("OPENAI_API_KEY").expect("Retrieve OPENAI_API_KEY from .env");
        let config = OpenAIConfig::new().with_api_key(openai_api_key);
        Self {
            client: Client::with_config(config),
        }
    }

    pub async fn generate_image(&self, prompt: String) -> Result<Vec<u8>, Box<dyn Error>> {
        println!("Working directory: {:?}", std::env::current_dir()?);
        let request = CreateImageEditRequestArgs::default()
            .model(ImageModel::GptImage2_2026_04_21)
            // .model(ImageModel::GptImage2_5Flare)
            // .background(ImageBackground::Transparent)
            .image("./assets/gnome.png")
            .output_format(ImageOutputFormat::Png)
            .prompt(prompt)
            .n(1)
            .quality(ImageQuality::Low)
            .size(ImageSize::S1024x1024)
            .user("async-openai")
            .build()?;

        let response = &self.client.images().edit(request).await?;

        let first_image = response
            .data
            .first()
            .ok_or("OpenAI returned no images in response")?;

        let b64_data = match first_image.as_ref() {
            Image::B64Json { b64_json, .. } => b64_json,
            Image::Url { .. } => return Err("Expected base64 PNG data, got URL".into()),
        };

        let png_bytes: Vec<u8> = STANDARD.decode(b64_data.as_str())?;

        Ok(png_bytes)
    }
}
