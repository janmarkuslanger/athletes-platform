pub mod discipline;
pub mod event;
pub mod exercise;
pub use discipline::SqliteDisciplineRepository;
pub use event::SqliteEventRepository;
pub use exercise::SqliteExerciseRepository;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use training::repository::RepositoryError;

pub async fn connect(path: &str) -> Result<SqlitePool, RepositoryError> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .map_err(|error| RepositoryError::new(&error.to_string()))?;

    sqlx::migrate!()
        .run(&pool)
        .await
        .map_err(|error| RepositoryError::new(&error.to_string()))?;

    Ok(pool)
}
