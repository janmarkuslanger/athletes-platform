use crate::{
    error::TrainingError,
    repository::{SessionRepository, WeekRepository},
    session::{Session, SessionId, SessionStatus},
    use_cases::get_week,
    week::IsoWeek,
};

pub async fn get_session(
    repo: &impl SessionRepository,
    id: SessionId,
) -> Result<Session, TrainingError> {
    repo.find_session(id)
        .await?
        .ok_or(TrainingError::SessionNotFound(id))
}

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

pub async fn set_session_status(
    repo: &impl SessionRepository,
    id: SessionId,
    status: SessionStatus,
) -> Result<Session, TrainingError> {
    let mut session = get_session(repo, id).await?;
    session.set_status(status);
    repo.update_session(&session).await?;
    Ok(session)
}

pub async fn update_session_note(
    repo: &impl SessionRepository,
    id: SessionId,
    note: Option<String>,
) -> Result<Session, TrainingError> {
    let mut session = get_session(repo, id).await?;
    session.update_note(note);
    repo.update_session(&session).await?;
    Ok(session)
}

pub async fn remove_session(
    repo: &impl SessionRepository,
    id: SessionId,
) -> Result<(), TrainingError> {
    get_session(repo, id).await?;
    repo.remove_session(id).await?;
    Ok(())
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

    #[tokio::test]
    async fn set_session_status_saves_new_status() {
        let week_repo = FakeWeekRepository::new();
        let session_repo = FakeSessionRepository::new();

        let iso_week = IsoWeek::new(2026, 50).unwrap();

        create_week(&week_repo, iso_week, None).await.unwrap();

        let session = create_session(Date::constant(2026, 12, 10));
        add_session(&week_repo, &session_repo, iso_week, session.clone())
            .await
            .unwrap();

        set_session_status(&session_repo, session.id(), SessionStatus::Done)
            .await
            .unwrap();

        let found_session = session_repo
            .find_session(session.id())
            .await
            .unwrap()
            .unwrap();

        assert_eq!(found_session.status(), SessionStatus::Done);
    }

    #[tokio::test]
    async fn set_session_status_rejects_unknown_session() {
        let week_repo = FakeWeekRepository::new();
        let session_repo = FakeSessionRepository::new();

        let iso_week = IsoWeek::new(2026, 50).unwrap();

        create_week(&week_repo, iso_week, None).await.unwrap();

        let session = create_session(Date::constant(2026, 12, 10));
        add_session(&week_repo, &session_repo, iso_week, session.clone())
            .await
            .unwrap();

        let result = set_session_status(
            &session_repo,
            SessionId::new(Uuid::from_u128(2234)),
            SessionStatus::Done,
        )
        .await;

        assert_eq!(
            result,
            Err(TrainingError::SessionNotFound(SessionId::new(
                Uuid::from_u128(2234)
            )))
        );
    }

    #[tokio::test]
    async fn update_session_note_saves_new_note() {
        let week_repo = FakeWeekRepository::new();
        let session_repo = FakeSessionRepository::new();

        let iso_week = IsoWeek::new(2026, 50).unwrap();

        create_week(&week_repo, iso_week, None).await.unwrap();

        let session = create_session(Date::constant(2026, 12, 10));
        add_session(&week_repo, &session_repo, iso_week, session.clone())
            .await
            .unwrap();

        update_session_note(&session_repo, session.id(), Some("Hello world".to_string()))
            .await
            .unwrap();

        let found_session = session_repo
            .find_session(session.id())
            .await
            .unwrap()
            .unwrap();

        assert_eq!(found_session.note(), Some("Hello world"));
    }

    #[tokio::test]
    async fn update_session_note_rejects_unknown_session() {
        let week_repo = FakeWeekRepository::new();
        let session_repo = FakeSessionRepository::new();

        let iso_week = IsoWeek::new(2026, 50).unwrap();

        create_week(&week_repo, iso_week, None).await.unwrap();

        let session = create_session(Date::constant(2026, 12, 10));
        add_session(&week_repo, &session_repo, iso_week, session.clone())
            .await
            .unwrap();

        let result = update_session_note(
            &session_repo,
            SessionId::new(Uuid::from_u128(2234)),
            Some("Whatever".to_string()),
        )
        .await;

        assert_eq!(
            result,
            Err(TrainingError::SessionNotFound(SessionId::new(
                Uuid::from_u128(2234)
            )))
        );
    }

    #[tokio::test]
    async fn remove_session_deletes_session() {
        let week_repo = FakeWeekRepository::new();
        let session_repo = FakeSessionRepository::new();

        let iso_week = IsoWeek::new(2026, 50).unwrap();

        create_week(&week_repo, iso_week, None).await.unwrap();

        let session = create_session(Date::constant(2026, 12, 10));
        add_session(&week_repo, &session_repo, iso_week, session.clone())
            .await
            .unwrap();

        let found_session = session_repo.find_session(session.id()).await.unwrap();

        assert!(found_session.is_some());

        remove_session(&session_repo, found_session.unwrap().id())
            .await
            .unwrap();

        let found_session = session_repo.find_session(session.id()).await.unwrap();

        assert!(found_session.is_none());
    }
}
