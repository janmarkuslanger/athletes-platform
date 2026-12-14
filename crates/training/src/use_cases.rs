use crate::{error::TrainingError, exercise::Exercise, repository::ExerciseRepository};

pub async fn list_exercises(
    repository: &impl ExerciseRepository,
) -> Result<Vec<Exercise>, TrainingError> {
    let exercises = repository.list().await?;
    Ok(exercises)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exercise::{ExerciseId, ExerciseName};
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
}
