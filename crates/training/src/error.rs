use crate::exercise::ExerciseNameError;
use crate::repository::RepositoryError;
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TrainingError {
    InvalidExerciseName(ExerciseNameError),
    Repository(RepositoryError),
}

impl fmt::Display for TrainingError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TrainingError::InvalidExerciseName(error) => {
                write!(f, "invalid exercise name: {}", error)
            }
            TrainingError::Repository(error) => {
                write!(f, "{}", error)
            }
        }
    }
}

impl From<ExerciseNameError> for TrainingError {
    fn from(error: ExerciseNameError) -> Self {
        Self::InvalidExerciseName(error)
    }
}

impl From<RepositoryError> for TrainingError {
    fn from(error: RepositoryError) -> Self {
        Self::Repository(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_correct_error_message() {
        assert_eq!(
            TrainingError::InvalidExerciseName(ExerciseNameError::Empty).to_string(),
            format!("invalid exercise name: {}", ExerciseNameError::Empty),
        )
    }
}
