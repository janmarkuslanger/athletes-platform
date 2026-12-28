use crate::{
    error::TrainingError,
    event::{Event, EventId},
    repository::EventRepository,
};

pub async fn list_events(repo: &impl EventRepository) -> Result<Vec<Event>, TrainingError> {
    let events = repo.list().await?;
    Ok(events)
}

pub async fn add_event(repo: &impl EventRepository, event: Event) -> Result<Event, TrainingError> {
    repo.save(&event).await?;
    Ok(event)
}

pub async fn record_event_result(
    repo: &impl EventRepository,
    id: EventId,
    result: &str,
) -> Result<Event, TrainingError> {
    let mut event = repo
        .find(id)
        .await?
        .ok_or(TrainingError::EventNotFound(id))?;
    event.record_result(result);
    repo.update(&event).await?;
    Ok(event)
}

#[cfg(test)]
mod tests {
    use jiff::civil::Date;
    use uuid::Uuid;

    use super::*;
    use crate::use_cases::fakes::FakeEventRepository;

    fn create_event(id: EventId) -> Event {
        Event::new(
            id,
            "Berlin Half",
            Date::constant(2027, 4, 4),
            None,
            None,
            None,
        )
        .unwrap()
    }

    #[tokio::test]
    async fn add_event_saves_event() {
        let repo = FakeEventRepository::new();
        let id = EventId::new(Uuid::from_u128(1));

        add_event(&repo, create_event(id)).await.unwrap();

        assert!(repo.find(id).await.unwrap().is_some());
    }

    #[tokio::test]
    async fn record_event_result_saves_result() {
        let repo = FakeEventRepository::new();
        let id = EventId::new(Uuid::from_u128(1));
        add_event(&repo, create_event(id)).await.unwrap();

        record_event_result(&repo, id, "1:42:10").await.unwrap();

        let saved = repo.find(id).await.unwrap().unwrap();
        assert_eq!(saved.result(), Some("1:42:10"));
    }

    #[tokio::test]
    async fn record_event_result_rejects_unknown_event() {
        let repo = FakeEventRepository::new();
        let id = EventId::new(Uuid::from_u128(1));

        let result = record_event_result(&repo, id, "1:42:10").await;

        assert_eq!(result, Err(TrainingError::EventNotFound(id)));
    }
}
