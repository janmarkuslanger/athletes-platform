use crate::{
    error::TrainingError,
    repository::{SessionRepository, WeekRepository},
    session::Session,
    use_cases::get_week,
    week::IsoWeek,
};

pub async fn add_session(
    week_repo: &impl WeekRepository,
    session_repo: &impl SessionRepository,
    week: IsoWeek,
    session: Session,
) -> Result<Session, TrainingError> {
    let mut training_week = get_week(week_repo, week).await?;
    training_week.add_session(session.clone())?;
    session_repo.add_session(week, &session).await?;
    Ok(session)
}

#[cfg(test)]
mod tests {
    use jiff::civil::Date;
    use uuid::Uuid;

    use crate::{
        session::{SessionForm, SessionId, SessionSource},
        training_week::TrainingWeekError,
        use_cases::{
            create_week,
            fakes::{FakeSessionRepository, FakeWeekRepository},
        },
    };

    use super::*;

    fn create_session(date: Date) -> Session {
        Session::new(
            SessionId::new(Uuid::from_u128(1)),
            date,
            SessionForm::Rest,
            None,
            SessionSource::Own,
            None,
            None,
        )
        .unwrap()
    }

    #[tokio::test]
    async fn add_session_saves_session_inside_week() {
        let week_repo = FakeWeekRepository::new();
        let session_repo = FakeSessionRepository::new();

        let iso_week = IsoWeek::new(2026, 50).unwrap();

        create_week(&week_repo, iso_week, None).await.unwrap();

        let session = create_session(Date::constant(2026, 12, 10));
        add_session(&week_repo, &session_repo, iso_week, session.clone())
            .await
            .unwrap();
        let session_id = session.id();
        let found_session = session_repo.find_session(session_id).await.unwrap();
        assert!(found_session.is_some());
    }

    #[tokio::test]
    async fn add_session_rejects_session_outside_week() {
        let week_repo = FakeWeekRepository::new();
        let session_repo = FakeSessionRepository::new();

        let iso_week = IsoWeek::new(2026, 50).unwrap();

        create_week(&week_repo, iso_week, None).await.unwrap();

        let session = create_session(Date::constant(2026, 10, 10));
        let result = add_session(&week_repo, &session_repo, iso_week, session).await;
        assert_eq!(
            result,
            Err(TrainingError::TrainingWeek(
                TrainingWeekError::SessionOutsideWeek
            ))
        );
    }

    #[tokio::test]
    async fn add_session_rejects_unknown_week() {
        let week_repo = FakeWeekRepository::new();
        let session_repo = FakeSessionRepository::new();

        let iso_week = IsoWeek::new(2026, 50).unwrap();

        let session = create_session(Date::constant(2026, 10, 10));
        let result = add_session(&week_repo, &session_repo, iso_week, session).await;
        assert_eq!(result, Err(TrainingError::WeekNotFound(iso_week)));
    }
}
