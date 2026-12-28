use crate::{
    error::TrainingError,
    exercise::ExerciseId,
    max_entry::MaxEntry,
    repository::{ExerciseRepository, MaxRepository},
};

pub async fn record_max(
    max_repo: &impl MaxRepository,
    exercise_repo: &impl ExerciseRepository,
    entry: MaxEntry,
) -> Result<MaxEntry, TrainingError> {
    let exercises = exercise_repo.list().await?;
    let exercise_exists = exercises
        .iter()
        .any(|exercise| exercise.id() == entry.exercise_id());

    if !exercise_exists {
        return Err(TrainingError::ExerciseNotFound(entry.exercise_id()));
    }

    max_repo.record(&entry).await?;
    Ok(entry)
}

pub async fn list_maxes(max_repo: &impl MaxRepository) -> Result<Vec<MaxEntry>, TrainingError> {
    let entries = max_repo.list().await?;
    Ok(entries)
}

pub async fn max_history(
    max_repo: &impl MaxRepository,
    exercise_id: ExerciseId,
) -> Result<Vec<MaxEntry>, TrainingError> {
    let entries = max_repo.history(exercise_id).await?;
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use jiff::civil::Date;
    use uuid::Uuid;

    use super::*;
    use crate::{
        exercise::{Exercise, ExerciseName},
        max_entry::MaxKind,
        prescription::{Side, Weight},
        use_cases::fakes::{FakeExerciseRepository, FakeMaxRepository},
    };

    fn create_entry(exercise_id: ExerciseId) -> MaxEntry {
        MaxEntry::new(
            exercise_id,
            MaxKind::OneRepMax,
            Side::Both,
            Some(Weight::from_grams(85_000)),
            Date::constant(2026, 12, 10),
            None,
        )
        .unwrap()
    }

    #[tokio::test]
    async fn record_max_saves_entry_for_known_exercise() {
        let max_repo = FakeMaxRepository::new();
        let exercise_repo = FakeExerciseRepository::new();
        let exercise_id = ExerciseId::new(Uuid::from_u128(1));
        exercise_repo
            .save(&Exercise::new(
                exercise_id,
                ExerciseName::new("Clean").unwrap(),
            ))
            .await
            .unwrap();

        record_max(&max_repo, &exercise_repo, create_entry(exercise_id))
            .await
            .unwrap();

        let history = max_repo.history(exercise_id).await.unwrap();
        assert_eq!(history, vec![create_entry(exercise_id)]);
    }

    #[tokio::test]
    async fn record_max_rejects_unknown_exercise() {
        let max_repo = FakeMaxRepository::new();
        let exercise_repo = FakeExerciseRepository::new();
        let exercise_id = ExerciseId::new(Uuid::from_u128(1));

        let result = record_max(&max_repo, &exercise_repo, create_entry(exercise_id)).await;

        assert_eq!(result, Err(TrainingError::ExerciseNotFound(exercise_id)));
    }
}
