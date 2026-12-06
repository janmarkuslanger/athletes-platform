#[derive(Debug)]
pub enum ExerciseNameError {
    Empty,
    TooLong,
}

pub struct ExerciseName(String);

impl ExerciseName {
    pub fn new(name: String) -> Result<Self, ExerciseNameError> {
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
    fn check_exercise_name_correctness() {
        let exercise_name = ExerciseName::new("Deadlift".to_string());
        assert_eq!(exercise_name.unwrap().as_str(), "Deadlift");
    }
}
