use std::env;

use aws_config::{BehaviorVersion, Region};
use aws_sdk_s3::config::{Config, Credentials};
use dotenvy::dotenv;

pub const AWS_S3_REGION_NAME: &str = "us-east-1";

pub async fn create_aws_s3_config() -> Result<(Config, String), Box<dyn std::error::Error>> {
    let credentials = Credentials::new("rustfsadmin", "rustfsadmin", None, None, "rustfs");

    let endpoint_url = if cfg!(debug_assertions) {
        String::from("http://localhost:9002")
    } else {
        dotenv().ok();
        env::var("AWS_S3_URL").expect("Retrieve AWS_S3_URL from .env")
    };

    let s3_config = Config::builder()
        .behavior_version(BehaviorVersion::latest())
        .region(Region::new(AWS_S3_REGION_NAME))
        .credentials_provider(credentials)
        .endpoint_url(endpoint_url.clone())
        .force_path_style(true)
        .build();

    Ok((s3_config, endpoint_url))
}
