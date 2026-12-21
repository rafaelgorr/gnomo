use aws_sdk_s3::{
    Client, Config,
    operation::get_object::{GetObjectError, GetObjectOutput},
    primitives::ByteStream,
};
use uuid::Uuid;

use crate::app_error::AppError;

pub struct AwsS3Client {
    client: Client,
    pub endpoint_url: String,
}

pub const AWS_S3_BUCKET_NAME: &str = "bucket-creation-by-api";

impl AwsS3Client {
    pub async fn get_object_url(&self, key: &String) -> Result<String, AppError> {
        Ok(format!(
            "{}/{}/{}?t={}",
            self.endpoint_url,
            AWS_S3_BUCKET_NAME,
            key,
            chrono::Utc::now().timestamp()
        ))
    }
}

impl AwsS3Client {
    pub fn new(config: &Config, endpoint_url: &String) -> Self {
        Self {
            client: Client::from_conf(config.clone()),
            endpoint_url: endpoint_url.clone(),
        }
    }

    pub fn create_aws_object_key(module: String, id: Uuid, extension: String) -> String {
        format!("{}/{}.{}", module, id, extension)
    }

    pub async fn put_object(&self, key: &String, body: ByteStream) -> Result<String, AppError> {
        let send_object = self
            .client
            .put_object()
            .bucket(AWS_S3_BUCKET_NAME)
            .key(key)
            .body(body)
            .send();

        match send_object.await {
            Ok(_) => {}
            Err(error) => {
                return Err(AppError::AwsS3Error(error.to_string()));
            }
        };

        Ok(self.get_object_url(key).await?)
    }

    pub async fn get_object(&self, key: &String) -> Result<Option<GetObjectOutput>, AppError> {
        let get_object = self
            .client
            .get_object()
            .bucket(AWS_S3_BUCKET_NAME)
            .key(key.clone())
            .send();

        let object = match get_object.await {
            Ok(object) => object,
            Err(error) => match error.into_service_error() {
                GetObjectError::NoSuchKey(_) => return Ok(None),
                error => return Err(AppError::AwsS3Error(error.to_string())),
            },
        };

        Ok(Some(object))
    }

    pub async fn delete_object(&self, key: &String) -> Result<(), AppError> {
        let delete_object = self
            .client
            .delete_object()
            .bucket(AWS_S3_BUCKET_NAME)
            .key(key.clone())
            .send();

        match delete_object.await {
            Ok(_) => {}
            Err(error) => return Err(AppError::AwsS3Error(error.to_string())),
        };

        Ok(())
    }
}
