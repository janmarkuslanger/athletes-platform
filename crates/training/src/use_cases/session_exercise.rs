use crate::{
    error::TrainingError,
    repository::{ExerciseRepository, SessionRepository},
    session::{SessionExercise, SessionId},
    use_cases::get_session,
};

pub async fn add_session_exercise(
    session_repo: &impl SessionRepository,
    exercise_repo: &impl ExerciseRepository,
    session_id: SessionId,
    new_exercise: SessionExercise,
) -> Result<SessionExercise, TrainingError> {
    let mut session = get_session(session_repo, session_id).await?;
    let exercises = exercise_repo.list().await?;
    let found_exercise = exercises
        .iter()
        .any(|exercise| exercise.id() == new_exercise.exercise_id());

    if !found_exercise {
        return Err(TrainingError::ExerciseNotFound(new_exercise.exercise_id()));
    }

    session.add_exercise(new_exercise.clone())?;

    session_repo.add_exercise(session_id, &new_exercise).await?;
    Ok(new_exercise)
}

#[cfg(test)]
mod tests {
    use jiff::civil::Date;
    use uuid::Uuid;

    use crate::{
        discipline::DisciplineId,
        exercise::{Exercise, ExerciseId, ExerciseName},
        prescription::{LoadTarget, RepsTarget, Side},
        session::{Session, SessionError, SessionExerciseId, SessionForm, SessionSource},
        set::ExerciseSet,
        use_cases::fakes::{FakeExerciseRepository, FakeSessionRepository},
        week::IsoWeek,
    };

    use super::*;

    fn create_session(form: SessionForm, discipline: Option<DisciplineId>) -> Session {
        Session::new(
            SessionId::new(Uuid::from_u128(1)),
            Date::constant(2028, 12, 10),
            form,
            discipline,
            SessionSource::Own,
            None,
            None,
        )
        .unwrap()
    }

    fn create_session_exercise(exercise_id: ExerciseId) -> SessionExercise {
        SessionExercise::new(
            SessionExerciseId::new(Uuid::from_u128(10)),
            exercise_id,
            false,
            None,
            vec![ExerciseSet::new(
                Side::Both,
                RepsTarget::Amrap,
                LoadTarget::Bodyweight,
            )],
        )
        .unwrap()
    }

    #[tokio::test]
    async fn add_session_exercise_saves_exercise() {
        let exercise_repo = FakeExerciseRepository::new();
        let exercise = Exercise::new(
            ExerciseId::new(Uuid::from_u128(1)),
            ExerciseName::new("Front Squat").unwrap(),
        );

        exercise_repo.save(&exercise).await.unwrap();

        let session_repo = FakeSessionRepository::new();
        let session = create_session(
            SessionForm::Sets,
            Some(DisciplineId::new(Uuid::from_u128(2))),
        );
        session_repo
            .add_session(IsoWeek::new(2026, 50).unwrap(), &session)
            .await
            .unwrap();

        let session_exercise = create_session_exercise(exercise.id());

        add_session_exercise(
            &session_repo,
            &exercise_repo,
            session.id(),
            session_exercise.clone(),
        )
        .await
        .unwrap();
        let found = session_repo
            .find_exercise(session_exercise.id())
            .await
            .unwrap();
        assert!(found.is_some());
    }

    #[tokio::test]
    async fn add_session_exercise_rejects_unknown_exercise() {
        let exercise_repo = FakeExerciseRepository::new();
        let session_repo = FakeSessionRepository::new();

        let session = create_session(
            SessionForm::Sets,
            Some(DisciplineId::new(Uuid::from_u128(12))),
        );

        session_repo
            .add_session(IsoWeek::new(2026, 1).unwrap(), &session)
            .await
            .unwrap();

        let session_exercise = create_session_exercise(ExerciseId::new(Uuid::from_u128(1)));

        let result = add_session_exercise(
            &session_repo,
            &exercise_repo,
            session.id(),
            session_exercise,
        )
        .await;
        assert_eq!(
            result,
            Err(TrainingError::ExerciseNotFound(ExerciseId::new(
                Uuid::from_u128(1)
            )))
        );
    }

    #[tokio::test]
    async fn add_session_exercise_rejects_session_without_sets() {
        // 1. FakeExerciseRepository erzeugen und die Übung darin speichern, damit die Prüfung auf den Pool bestanden wird,
        let exercise_repo = FakeExerciseRepository::new();
        let exercise = Exercise::new(
            ExerciseId::new(Uuid::from_u128(1)),
            ExerciseName::new("Deadlift").unwrap(),
        );
        exercise_repo.save(&exercise).await.unwrap();

        let session_repo = FakeSessionRepository::new();
        let session = create_session(
            SessionForm::Free,
            Some(DisciplineId::new(Uuid::from_u128(2))),
        );
        session_repo
            .add_session(IsoWeek::new(2026, 50).unwrap(), &session)
            .await
            .unwrap();
        let session_exercise = create_session_exercise(exercise.id());
        let result = add_session_exercise(
            &session_repo,
            &exercise_repo,
            session.id(),
            session_exercise,
        )
        .await;

        assert_eq!(
            result,
            Err(TrainingError::Session(SessionError::ExercisesNotAllowed))
        );
    }
}
