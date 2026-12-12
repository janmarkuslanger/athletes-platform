use crate::exercise::ExerciseNameError;
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TrainingError {
    InvalidExerciseName(ExerciseNameError),
}

impl fmt::Display for TrainingError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TrainingError::InvalidExerciseName(error) => {
                write!(f, "invalid exercise name: {}", error)
            }
        }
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
