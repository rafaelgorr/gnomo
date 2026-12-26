use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::Deserialize;

#[derive(Deserialize)]
struct MigrationOp {
    execute: Vec<SqlStep>,
}

#[derive(Deserialize)]
struct SqlStep {
    sql: String,
}

fn migration_dirs(path: impl AsRef<Path>) -> std::io::Result<Vec<PathBuf>> {
    let mut dirs = fs::read_dir(path)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && path.join("ops.json").exists())
        .collect::<Vec<_>>();

    dirs.sort();
    Ok(dirs)
}

pub async fn run_prisma8_migrations(pool: &sqlx::PgPool) -> Result<(), Box<dyn std::error::Error>> {
    let dirs = migration_dirs(Path::new("../core/db/prisma/migrations/app"))?;

    for dir in dirs {
        let ops_path = dir.join("ops.json");
        if !ops_path.exists() {
            continue; // skips non-migration folders like `refs`
        }

        let json_str = fs::read_to_string(&ops_path)?;
        let ops: Vec<MigrationOp> = serde_json::from_str(&json_str)?;

        for op in ops {
            for step in op.execute {
                sqlx::raw_sql(sqlx::AssertSqlSafe(step.sql))
                    .execute(pool)
                    .await?;
            }
        }
    }

    Ok(())
}
