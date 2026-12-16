use std::fmt;
use uuid::Uuid;

#[derive(Debug, PartialEq)]
pub enum ExerciseNameError {
    Empty,
    TooLong,
}

impl fmt::Display for ExerciseNameError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ExerciseNameError::Empty => write!(f, "exercise name is not allowed to be empty"),
            ExerciseNameError::TooLong => write!(
                f,
                "exercise name must be at most {} characters",
                ExerciseName::MAX_LENGTH
            ),
        }
    }
}

impl std::error::Error for ExerciseNameError {}

#[derive(Debug, PartialEq, Clone)]
pub struct ExerciseName(String);

impl ExerciseName {
    pub const MAX_LENGTH: usize = 100;

    pub fn new(name: &str) -> Result<Self, ExerciseNameError> {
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

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct ExerciseId(Uuid);

impl ExerciseId {
    pub fn new(uuid: Uuid) -> Self {
        Self(uuid)
    }

    pub fn as_uuid(&self) -> Uuid {
        self.0
    }
}

impl fmt::Display for ExerciseId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Display for ExerciseName {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct Exercise {
    id: ExerciseId,
    name: ExerciseName,
}

impl Exercise {
    pub fn new(id: ExerciseId, name: ExerciseName) -> Self {
        Self { id, name }
    }

    pub fn id(&self) -> ExerciseId {
        self.id
    }

    pub fn name(&self) -> &ExerciseName {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accept_name() {
        let exercise_name = ExerciseName::new("Deadlift");
        assert_eq!(exercise_name.unwrap().as_str(), "Deadlift");

        let exercise_name = ExerciseName::new(&"A".repeat(ExerciseName::MAX_LENGTH));
        assert_eq!(
            exercise_name.unwrap().as_str(),
            "A".repeat(ExerciseName::MAX_LENGTH)
        );
    }

    #[test]
    fn trim_name_with_whitespace() {
        let exercise_name = ExerciseName::new("  Backsquat ");
        assert_eq!(exercise_name.unwrap().as_str(), "Backsquat");
    }

    #[test]
    fn reject_empty_name() {
        let exercise_name = ExerciseName::new("");
        assert_eq!(exercise_name, Err(ExerciseNameError::Empty));
    }

    #[test]
    fn reject_name_with_only_whitespace() {
        let exercise_name = ExerciseName::new("         ");
        assert_eq!(exercise_name, Err(ExerciseNameError::Empty));
    }

    #[test]
    fn reject_too_long_name() {
        let exercise_name = ExerciseName::new(&"A".repeat(ExerciseName::MAX_LENGTH + 1));
        assert_eq!(exercise_name, Err(ExerciseNameError::TooLong));
    }

    #[test]
    fn accept_uuid() {
        let uuid = Uuid::from_u128(42);
        let exercise_id = ExerciseId::new(uuid);
        assert_eq!(exercise_id.as_uuid(), uuid);
    }

    #[test]
    fn display_method_is_same_for_exercise_id() {
        let uuid = Uuid::from_u128(42);
        let exercise_id = ExerciseId::new(uuid);
        assert_eq!(exercise_id.to_string(), uuid.to_string());
    }

    #[test]
    fn display_method_is_same_for_exercise_name() {
        let name = "Deadlift";
        let exercise_name = ExerciseName::new(name);
        assert_eq!(exercise_name.unwrap().to_string(), name);
    }

    #[test]
    fn create_exercise() {
        let uuid = Uuid::from_u128(42);
        let id = ExerciseId::new(uuid);
        let exercise_name = "Clean & Jerk";
        let name = ExerciseName::new(exercise_name);
        let exercise = Exercise::new(id, name.unwrap());
        assert_eq!(exercise.id(), id);
        assert_eq!(exercise.name().as_str(), exercise_name);
    }

    #[test]
    fn empty_error_message_is_shown() {
        assert_eq!(
            ExerciseNameError::Empty.to_string(),
            "exercise name is not allowed to be empty"
        );
    }

    #[test]
    fn too_long_error_message_is_shown() {
        assert_eq!(
            ExerciseNameError::TooLong.to_string(),
            format!(
                "exercise name must be at most {} characters",
                ExerciseName::MAX_LENGTH
            ),
        );
    }
}
