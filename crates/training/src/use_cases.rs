use crate::{error::TrainingError, exercise::Exercise, repository::ExerciseRepository};

pub async fn list_exercises(
    repository: &impl ExerciseRepository,
) -> Result<Vec<Exercise>, TrainingError> {
    let exercises = repository.list().await?;
    Ok(exercises)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository::RepositoryError;

    struct StubRepository;

    impl ExerciseRepository for StubRepository {
        async fn list(&self) -> Result<Vec<Exercise>, RepositoryError> {
            Ok(Vec::new())
        }
        async fn save(&self, _: &Exercise) -> Result<(), RepositoryError> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn list_exercises_returns_ok() {
        assert!(list_exercises(&StubRepository).await.is_ok())
    }
}
