use crate::exercise::{Exercise, ExerciseName};
use std::fmt;
use std::future::Future;

pub trait ExerciseRepository {
    fn list(&self) -> impl Future<Output = Result<Vec<Exercise>, RepositoryError>> + Send;
    fn save(&self, exercise: &Exercise)
    -> impl Future<Output = Result<(), RepositoryError>> + Send;
    fn find_by_name(
        &self,
        name: &ExerciseName,
    ) -> impl Future<Output = Result<Option<Exercise>, RepositoryError>> + Send;
}

#[derive(Debug, PartialEq)]
pub struct RepositoryError {
    message: String,
}

impl RepositoryError {
    pub fn new(message: &str) -> Self {
        Self {
            message: message.to_string(),
        }
    }
}

impl std::error::Error for RepositoryError {}

impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "repository error: {}", self.message)
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::exercise::ExerciseId;

    struct RepositoryStub;

    impl ExerciseRepository for RepositoryStub {
        async fn list(&self) -> Result<Vec<Exercise>, RepositoryError> {
            Ok(Vec::new())
        }
        async fn find_by_name(
            &self,
            _: &ExerciseName,
        ) -> Result<Option<Exercise>, RepositoryError> {
            Ok(None)
        }
        async fn save(&self, _: &Exercise) -> Result<(), RepositoryError> {
            Ok(())
        }
    }

    #[test]
    fn display_correct_error_message() {
        let message = "database is locked";
        assert_eq!(
            RepositoryError::new(message).to_string(),
            format!("repository error: {}", message)
        )
    }

    #[tokio::test]
    async fn stub_implements_repository() {
        let id = ExerciseId::new(Uuid::from_u128(42));
        let name = ExerciseName::new("Snatch").unwrap();
        let exercise = Exercise::new(id, name);

        assert!(RepositoryStub.list().await.unwrap().is_empty());
        assert!(RepositoryStub.save(&exercise).await.is_ok());

        let name = ExerciseName::new("Deadlift").unwrap();
        assert!(RepositoryStub.find_by_name(&name).await.unwrap().is_none())
    }
}
