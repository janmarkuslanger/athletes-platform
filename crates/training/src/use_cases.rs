use crate::{
    error::TrainingError,
    exercise::{Exercise, ExerciseId, ExerciseName},
    repository::ExerciseRepository,
};

pub async fn list_exercises(
    repository: &impl ExerciseRepository,
) -> Result<Vec<Exercise>, TrainingError> {
    let exercises = repository.list().await?;
    Ok(exercises)
}

pub async fn add_exercise(
    repository: &impl ExerciseRepository,
    id: ExerciseId,
    name: &str,
) -> Result<Exercise, TrainingError> {
    let name = ExerciseName::new(name)?;
    let exercises = list_exercises(repository).await?;
    for exercise in &exercises {
        if exercise.name().as_str().to_lowercase() == name.as_str().to_lowercase() {
            return Err(TrainingError::DuplicateExerciseName(
                exercise.name().clone(),
            ));
        }
    }

    let exercise = Exercise::new(id, name);
    repository.save(&exercise).await?;
    Ok(exercise)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exercise::{ExerciseId, ExerciseName, ExerciseNameError};
    use crate::repository::RepositoryError;
    use std::sync::Mutex;
    use uuid::Uuid;

    struct FakeRepository {
        exercises: Mutex<Vec<Exercise>>,
    }

    impl FakeRepository {
        fn new() -> Self {
            Self {
                exercises: Mutex::new(Vec::new()),
            }
        }
    }

    impl ExerciseRepository for FakeRepository {
        async fn list(&self) -> Result<Vec<Exercise>, RepositoryError> {
            let exercises = self.exercises.lock().unwrap();
            Ok(exercises.clone())
        }
        async fn save(&self, exercise: &Exercise) -> Result<(), RepositoryError> {
            let mut exercises = self.exercises.lock().unwrap();
            exercises.push(exercise.clone());
            Ok(())
        }
    }

    fn create_exercise(id: u128, name: &str) -> Exercise {
        let id = ExerciseId::new(Uuid::from_u128(id));
        let name = ExerciseName::new(name);
        Exercise::new(id, name.unwrap())
    }

    #[tokio::test]
    async fn list_exercises_returns_saved_exercises() {
        let repo = FakeRepository::new();
        let deadlift = create_exercise(48, "Deadlift");
        repo.save(&deadlift).await.unwrap();

        let exercises = list_exercises(&repo).await.unwrap();
        assert_eq!(exercises, vec![deadlift.clone()]);

        let benchpress = create_exercise(50, "Benchpress");
        repo.save(&benchpress).await.unwrap();
        let exercises = list_exercises(&repo).await.unwrap();
        assert_eq!(exercises, vec![deadlift, benchpress]);
    }

    #[tokio::test]
    async fn add_correct_exercise() {
        let repo = FakeRepository::new();
        let id = ExerciseId::new(Uuid::from_u128(48));
        let exercise = add_exercise(&repo, id, "Deadlift").await.unwrap();
        assert_eq!(exercise.id(), id);
        assert_eq!(exercise.name().as_str(), "Deadlift");
        let exercises = list_exercises(&repo).await.unwrap();
        assert_eq!(exercises.len(), 1);
    }

    #[tokio::test]
    async fn add_empty_exercise_shows_error() {
        let repo = FakeRepository::new();
        let id = ExerciseId::new(Uuid::from_u128(48));
        let result = add_exercise(&repo, id, "").await;
        assert_eq!(
            result,
            Err(TrainingError::InvalidExerciseName(ExerciseNameError::Empty))
        );
        let exercises = list_exercises(&repo).await.unwrap();
        assert_eq!(exercises.len(), 0);
    }

    #[tokio::test]
    async fn add_exact_duplicated_exercise_shows_error() {
        let repo = FakeRepository::new();
        let id = ExerciseId::new(Uuid::from_u128(48));
        let result = add_exercise(&repo, id, "Deadlift").await;
        let exercises = list_exercises(&repo).await.unwrap();
        assert!(&result.is_ok());
        assert_eq!(exercises.len(), 1);

        let id = ExerciseId::new(Uuid::from_u128(40));
        let result = add_exercise(&repo, id, "Deadlift").await;
        assert_eq!(
            result,
            Err(TrainingError::DuplicateExerciseName(
                ExerciseName::new("Deadlift").unwrap()
            ))
        );
    }

    #[tokio::test]
    async fn add_different_duplicated_exercise_shows_error() {
        let repo = FakeRepository::new();
        let id = ExerciseId::new(Uuid::from_u128(48));
        let result = add_exercise(&repo, id, "Deadlift").await;
        let exercises = list_exercises(&repo).await.unwrap();
        assert!(&result.is_ok());
        assert_eq!(exercises.len(), 1);

        let id = ExerciseId::new(Uuid::from_u128(40));
        let result = add_exercise(&repo, id, "        deadlift ").await;
        assert_eq!(
            result,
            Err(TrainingError::DuplicateExerciseName(
                ExerciseName::new("Deadlift").unwrap()
            ))
        );
    }
}
