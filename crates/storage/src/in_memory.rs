use std::sync::RwLock;
use training::{
    exercise::Exercise,
    repository::{ExerciseRepository, RepositoryError},
};

#[derive(Debug, Default)]
pub struct InMemoryExerciseRepository {
    exercises: RwLock<Vec<Exercise>>,
}

impl ExerciseRepository for InMemoryExerciseRepository {
    async fn list(&self) -> Result<Vec<Exercise>, RepositoryError> {
        match self.exercises.read() {
            Ok(exercises) => Ok(exercises.clone()),
            Err(error) => Err(RepositoryError::new(&error.to_string())),
        }
    }
    async fn save(&self, exercise: &Exercise) -> Result<(), RepositoryError> {
        let mut exercises = match self.exercises.write() {
            Ok(exercises) => exercises,
            Err(error) => return Err(RepositoryError::new(&error.to_string())),
        };
        exercises.push(exercise.clone());
        Ok(())
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use training::exercise::{ExerciseId, ExerciseName};
    use uuid::Uuid;

    fn create_exercise(id: u128, name: &str) -> Exercise {
        let id = ExerciseId::new(Uuid::from_u128(id));
        let name = ExerciseName::new(name);
        Exercise::new(id, name.unwrap())
    }

    #[tokio::test]
    async fn listing_is_empty_on_init() {
        let repo = InMemoryExerciseRepository::default();
        let exercises = repo.list().await.unwrap();
        assert_eq!(exercises.len(), 0)
    }

    #[tokio::test]
    async fn saving_exercises_works() {
        let repo = InMemoryExerciseRepository::default();
        let clean = create_exercise(48, "Clean");
        let deadlift = create_exercise(49, "Deadlift");

        repo.save(&clean).await.unwrap();
        repo.save(&deadlift).await.unwrap();

        let exercises = repo.list().await.unwrap();
        assert_eq!(exercises, vec![clean, deadlift])
    }
}
