use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use training::{
    exercise::{Exercise, ExerciseId, ExerciseName},
    repository::{ExerciseRepository, RepositoryError},
};
use uuid::Uuid;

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

pub struct SqliteExerciseRepository {
    pool: SqlitePool,
}

impl SqliteExerciseRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

impl ExerciseRepository for SqliteExerciseRepository {
    async fn list(&self) -> Result<Vec<training::exercise::Exercise>, RepositoryError> {
        let rows = sqlx::query!("SELECT id, name FROM exercises ORDER BY id")
            .fetch_all(&self.pool)
            .await
            .map_err(|error| RepositoryError::new(&error.to_string()))?;

        let mut exercises = Vec::new();

        for row in &rows {
            let uuid = Uuid::parse_str(&row.id).map_err(|error| {
                RepositoryError::new(&format!("invalid id in database: {error}"))
            })?;
            let id = ExerciseId::new(uuid);
            let name = ExerciseName::new(&row.name).map_err(|error| {
                RepositoryError::new(&format!("invalid name in database: {error}"))
            })?;
            let exercise = Exercise::new(id, name);
            exercises.push(exercise);
        }

        Ok(exercises)
    }
    async fn save(&self, exercise: &Exercise) -> Result<(), RepositoryError> {
        let id = exercise.id().to_string();
        let name = exercise.name().as_str();
        sqlx::query!("INSERT INTO exercises (id, name) VALUES (?, ?)", id, name)
            .execute(&self.pool)
            .await
            .map_err(|error| RepositoryError::new(&error.to_string()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_exercise(id: u128, name: &str) -> Exercise {
        Exercise::new(
            ExerciseId::new(Uuid::from_u128(id)),
            ExerciseName::new(name).unwrap(),
        )
    }

    #[tokio::test]
    async fn create_and_list_exercises() {
        let pool = connect(":memory:").await.unwrap();
        let repository = SqliteExerciseRepository::new(pool);
        let snatch = create_exercise(48, "Snatch");
        let squat = create_exercise(1, "Squat");
        repository.save(&snatch).await.unwrap();
        repository.save(&squat).await.unwrap();
        let exercises = repository.list().await.unwrap();
        assert_eq!(exercises, vec![squat, snatch]);
    }

    #[tokio::test]
    async fn rejects_duplicate_name_ignoring_case() {
        let pool = connect(":memory:").await.unwrap();
        let repository = SqliteExerciseRepository::new(pool);
        let snatch = create_exercise(48, "Snatch");
        let snatch_small = create_exercise(1, "snatch");
        repository.save(&snatch).await.unwrap();
        let result = repository.save(&snatch_small).await;
        assert!(result.is_err());
        let exercises = repository.list().await.unwrap();
        assert_eq!(exercises.len(), 1);
    }
}
