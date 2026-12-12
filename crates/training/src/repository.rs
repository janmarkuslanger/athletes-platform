use crate::exercise::Exercise;
use std::fmt;

pub trait ExerciseRepository {
    fn list(&self) -> Result<Vec<Exercise>, RepositoryError>;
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
    use super::*;

    struct RepositoryStub;

    impl ExerciseRepository for RepositoryStub {
        fn list(&self) -> Result<Vec<Exercise>, RepositoryError> {
            Ok(Vec::new())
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
    fn stub_returns_empty_list() {
        assert!(RepositoryStub.list().unwrap().is_empty());
    }
}
