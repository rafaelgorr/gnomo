use aws_sdk_s3::{Client, Config, error::DisplayErrorContext, primitives::ByteStream};

use crate::app_error::AppError;

pub struct AwsS3Client {
    client: Client,
}

impl AwsS3Client {
    pub fn new(config: &Config) -> Self {
        Self {
            client: Client::from_conf(config.clone()),
        }
    }

    pub async fn put_object(&self, key: String, body: ByteStream) -> Result<(), AppError> {
        let send_object = self
            .client
            .put_object()
            .bucket("bucket-creation-by-api")
            .key(key)
            .body(body)
            .send();

        match send_object.await {
            Ok(_) => Ok(()),
            Err(error) => {
                dbg!("{}", DisplayErrorContext(&error));
                return Err(AppError::AwsS3Error(error.to_string()));
            }
        }
    }
}
