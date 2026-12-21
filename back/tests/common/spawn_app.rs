use std::{
    fs,
    path::{Path, PathBuf},
};

use axum::Router;
use back::app::create_app;
use sqlx::{Pool, Postgres};

use super::{aws::spawn_aws_s3_config, redis::spawn_redis_connection_pool};

pub struct SpawnAppResult {
    pub app: Router,
    pub redis_pool: deadpool_redis::Pool,
    pub aws_s3: (aws_sdk_s3::Config, String),
}

pub type TestResult = Result<(), Box<dyn std::error::Error + Send + Sync>>;

fn migration_dirs(path: impl AsRef<Path>) -> std::io::Result<Vec<PathBuf>> {
    let mut dirs = fs::read_dir(path)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect::<Vec<_>>();

    dirs.sort();

    Ok(dirs)
}

pub async fn spawn_app(pool: &Pool<Postgres>) -> SpawnAppResult {
    let dirs = migration_dirs(Path::new("../core/db/prisma/migrations")).unwrap();

    for dir in dirs {
        let sql = std::fs::read_to_string(dir.join("migration.sql"));

        let sql_str = match sql {
            Ok(str) => str,
            Err(_) => panic!(),
        };

        let _ = sqlx::raw_sql(sqlx::AssertSqlSafe(sql_str))
            .execute(pool)
            .await;
    }

    let redis_pool = match spawn_redis_connection_pool().await {
        Ok(connection) => connection,
        Err(error) => panic!("{}", error.to_string()),
    };

    let (s3_config, endpoint_url) = match spawn_aws_s3_config().await {
        Ok(connection) => connection,
        Err(error) => panic!("{}", error.to_string()),
    };

    let app = create_app(&pool, &redis_pool, (&s3_config, endpoint_url.clone())).await;
    SpawnAppResult {
        app,
        redis_pool,
        aws_s3: (s3_config, endpoint_url),
    }
}
