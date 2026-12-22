use axum::http::StatusCode;
use axum_test::{
    TestServer,
    multipart::{MultipartForm, Part},
};
use back::{
    client::aws::AwsS3Client, contracts::kitchen::models::UpdateRecipeImageResponse,
    modules::recipe::dto::dtos::RecipeDto,
};
use sqlx::{Pool, Postgres};

use crate::{
    builders::{
        recipe::{TestRecipeBuilder, recipe::TestRecipeBuilderResult},
        traits::TestBuilder,
    },
    common::spawn_app::{SpawnAppResult, TestResult, spawn_app},
};
#[sqlx::test]
async fn update_recipe_image(pool: Pool<Postgres>) -> TestResult {
    let SpawnAppResult {
        app,
        redis_pool,
        aws_s3,
    } = spawn_app(&pool).await;

    let (s3_config, s3_endpoint_url) = aws_s3;

    let TestRecipeBuilderResult { recipe, .. } = TestRecipeBuilder::new(&RecipeDto {
        name: String::from("Recipe 1"),
        description: Some(String::from("This is a test recipe")),
        prep_time: 60,
        cook_time: 30,
    })
    .build(&pool, &redis_pool)
    .await?;

    let file_bytes = b"fake-png-binary-content".to_vec();
    let file_part = Part::bytes(file_bytes.clone())
        .file_name("fake.png")
        .mime_type("image/png");

    let form = MultipartForm::new().add_part("file", file_part);

    let server = TestServer::new(app.clone());
    let response = server
        .put(format!("/api/kitchen/recipes/{}/image", recipe.id).as_str())
        .multipart(form)
        .await;

    assert_eq!(response.status_code(), StatusCode::OK);

    let UpdateRecipeImageResponse { url } = response.json();

    let aws_client = AwsS3Client::new(&s3_config, &s3_endpoint_url);

    let object_key =
        AwsS3Client::create_aws_object_key(String::from("recipes"), recipe.id, String::from("png"));
    let object_option = aws_client.get_object(&object_key).await?;

    assert!(url.contains(&s3_endpoint_url));
    assert!(object_option.is_some());
    let object = object_option.unwrap();

    let object_vec = object.body.collect().await?.into_bytes();

    assert!(file_bytes == object_vec.as_ref());

    Ok(())
}
