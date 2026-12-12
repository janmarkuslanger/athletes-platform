use crate::exercise::Exercise;
use crate::exercise::ExerciseName;
use std::fmt;

pub trait ExerciseRepository {
    fn list(&self) -> Result<Vec<Exercise>, RepositoryError>;
    fn save(&self, exercise: &Exercise) -> Result<(), RepositoryError>;
    fn find_by_name(&self, name: &ExerciseName) -> Result<Option<Exercise>, RepositoryError>;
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
        fn list(&self) -> Result<Vec<Exercise>, RepositoryError> {
            Ok(Vec::new())
        }
        fn find_by_name(&self, _: &ExerciseName) -> Result<Option<Exercise>, RepositoryError> {
            Ok(None)
        }
        fn save(&self, _: &Exercise) -> Result<(), RepositoryError> {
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

    #[test]
    fn stub_implements_repository() {
        let id = ExerciseId::new(Uuid::from_u128(42));
        let name = ExerciseName::new("Snatch").unwrap();
        let exercise = Exercise::new(id, name);

        assert!(RepositoryStub.list().unwrap().is_empty());
        assert!(RepositoryStub.save(&exercise).is_ok());

        let name = ExerciseName::new("Deadlift").unwrap();
        assert!(RepositoryStub.find_by_name(&name).unwrap().is_none())
    }
}
