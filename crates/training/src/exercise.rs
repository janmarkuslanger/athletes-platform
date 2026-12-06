#[derive(Debug)]
pub enum ExerciseNameError {
    Empty,
    TooLong,
}

pub struct ExerciseName(String);

impl ExerciseName {
    pub const MAX_LENGTH: usize = 100;

    pub fn new(name: String) -> Result<Self, ExerciseNameError> {
        let name = String::from(name.trim());

        if name.is_empty() {
            return Err(ExerciseNameError::Empty);
        }

        if name.chars().count() > Self::MAX_LENGTH {
            return Err(ExerciseNameError::TooLong);
        }

        Ok(Self(name))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accept_name() {
        let exercise_name = ExerciseName::new("Deadlift".to_string());
        assert_eq!(exercise_name.unwrap().as_str(), "Deadlift");

        let exercise_name = ExerciseName::new("A".repeat(ExerciseName::MAX_LENGTH));
        assert_eq!(
            exercise_name.unwrap().as_str(),
            "A".repeat(ExerciseName::MAX_LENGTH)
        );
    }

    #[test]
    fn trim_name_with_whitespace() {
        let exercise_name = ExerciseName::new("  Backsquat ".to_string());
        assert_eq!(exercise_name.unwrap().as_str(), "Backsquat");
    }

    #[test]
    fn reject_empty_name() {
        let exercise_name = ExerciseName::new("".to_string());
        assert!(exercise_name.is_err());
    }

    #[test]
    fn reject_name_with_only_whitespace() {
        let exercise_name = ExerciseName::new("         ".to_string());
        assert!(exercise_name.is_err());
    }

    #[test]
    fn reject_too_long_name() {
        let exercise_name = ExerciseName::new("A".repeat(ExerciseName::MAX_LENGTH + 1));
        assert!(exercise_name.is_err());
    }
}
