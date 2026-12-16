use aws_sdk_s3::{Client, Config, primitives::ByteStream};

use crate::app_error::AppError;

pub struct AwsS3Client {
    client: Client,
}

pub const AWS_S3_BUCKET_NAME: &str = "bucket-creation-by-api";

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
            .bucket(AWS_S3_BUCKET_NAME)
            .key(key)
            .body(body)
            .send();

        match send_object.await {
            Ok(_) => Ok(()),
            Err(error) => Err(AppError::AwsS3Error(error.to_string())),
        }
    }
}
