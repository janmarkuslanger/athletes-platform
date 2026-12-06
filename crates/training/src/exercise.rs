#[derive(Debug)]
pub enum ExerciseNameError {
    Empty,
    TooLong,
}

pub struct ExerciseName(String);

impl ExerciseName {
    pub fn new(name: String) -> Result<Self, ExerciseNameError> {
        let name = String::from(name.trim());

        if name.is_empty() {
            return Err(ExerciseNameError::Empty);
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
    }

    #[test]
    fn trim_name_with_whitespace() {
        let exercise_name = ExerciseName::new("  Lindlar ".to_string());
        assert_eq!(exercise_name.unwrap().as_str(), "Lindlar");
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
}
