use aws_config::{BehaviorVersion, Region};
use aws_sdk_s3::config::{Config, Credentials};

pub async fn spawn_aws_s3_config() -> Result<(Config, String), Box<dyn std::error::Error>> {
    let credentials = Credentials::new("rustfsadmin", "rustfsadmin", None, None, "rustfs");

    let endpoint_url = String::from("http://localhost:9004/");

    let s3_config = Config::builder()
        .behavior_version(BehaviorVersion::latest())
        .region(Region::new("us-east-1"))
        .credentials_provider(credentials)
        .endpoint_url(endpoint_url.clone())
        .force_path_style(true)
        .build();

    Ok((s3_config, endpoint_url))
}
