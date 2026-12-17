use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use training::exercise::Exercise;

/// Request to add a new exercise to the pool.
#[derive(Deserialize, JsonSchema)]
pub struct AddExerciseRequest {
    /// Name of the new exercise. Leading and trailing spaces are removed;
    /// it must not be empty, has at most 100 characters and must be unique, ignoring case.
    pub name: String,
}

/// An exercise in the pool.
#[derive(Debug, Serialize, Deserialize, JsonSchema, PartialEq)]
pub struct ExerciseResponse {
    /// ID of the exercise.
    pub id: String,
    /// Name of the exercise.
    pub name: String,
}

impl From<&Exercise> for ExerciseResponse {
    fn from(value: &Exercise) -> Self {
        Self {
            id: value.id().to_string(),
            name: value.name().to_string(),
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use training::exercise::{ExerciseId, ExerciseName};
    use uuid::Uuid;

    #[test]
    fn convert_exercise_to_response() {
        let name = "Deadlift";
        let uuid = Uuid::from_u128(48);
        let exercise = Exercise::new(ExerciseId::new(uuid), ExerciseName::new(name).unwrap());

        let response = ExerciseResponse::from(&exercise);

        assert_eq!(response.id, uuid.to_string());
        assert_eq!(response.name, name.to_string())
    }
}
