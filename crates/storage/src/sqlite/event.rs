use sqlx::SqlitePool;
use training::{
    event::{Event, EventId},
    prescription::Meters,
    repository::{EventRepository, RepositoryError},
};
use uuid::Uuid;

struct EventRow {
    id: String,
    name: String,
    date: String,
    distance_meters: Option<u32>,
    goal: Option<String>,
    result: Option<String>,
}

impl EventRow {
    fn into_event(self) -> Result<Event, RepositoryError> {
        let uuid = Uuid::parse_str(&self.id)
            .map_err(|error| RepositoryError::new(&format!("invalid id in database: {error}")))?;

        let date = self
            .date
            .parse()
            .map_err(|error| RepositoryError::new(&format!("invalid date in database: {error}")))?;
        let distance = self.distance_meters.map(Meters::new);
        Event::new(
            EventId::new(uuid),
            &self.name,
            date,
            distance,
            self.goal,
            self.result,
        )
        .map_err(|error| RepositoryError::new(&format!("invalid event in database: {error}")))
    }
}

pub struct SqliteEventRepository {
    pool: SqlitePool,
}

impl SqliteEventRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

impl EventRepository for SqliteEventRepository {
    async fn list(&self) -> Result<Vec<Event>, RepositoryError> {
        let rows = sqlx::query_as!(
            EventRow,
            r#"SELECT id, name, date, distance_meters AS "distance_meters: u32", goal, result
               FROM events ORDER BY date"#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|error| RepositoryError::new(&error.to_string()))?;

        let mut events = Vec::new();
        for row in rows {
            events.push(row.into_event()?);
        }
        Ok(events)
    }

    async fn find(&self, id: EventId) -> Result<Option<Event>, RepositoryError> {
        let id = id.to_string();
        let row = sqlx::query_as!(
            EventRow,
            r#"SELECT id, name, date, distance_meters AS "distance_meters: u32", goal, result
               FROM events WHERE id = ?"#,
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| RepositoryError::new(&error.to_string()))?;

        match row {
            Some(row) => Ok(Some(row.into_event()?)),
            None => Ok(None),
        }
    }

    async fn save(&self, event: &Event) -> Result<(), RepositoryError> {
        let id = event.id().to_string();
        let name = event.name();
        let date = event.date().to_string();
        let distance: Option<u32> = event.distance().map(|m| m.meters());
        let goal = event.goal();
        let result = event.result();
        sqlx::query!(
            "INSERT INTO events (id, name, date, distance_meters, goal, result)
             VALUES (?, ?, ?, ?, ?, ?)",
            id,
            name,
            date,
            distance,
            goal,
            result
        )
        .execute(&self.pool)
        .await
        .map_err(|error| RepositoryError::new(&error.to_string()))?;
        Ok(())
    }

    async fn update(&self, event: &Event) -> Result<(), RepositoryError> {
        let id = event.id().to_string();
        let name = event.name();
        let date = event.date().to_string();
        let distance: Option<u32> = event.distance().map(|m| m.meters());
        let goal = event.goal();
        let result = event.result();
        sqlx::query!(
            "UPDATE events
             SET name = ?, date = ?, distance_meters = ?, goal = ?, result = ?
             WHERE id = ?",
            name,
            date,
            distance,
            goal,
            result,
            id
        )
        .execute(&self.pool)
        .await
        .map_err(|error| RepositoryError::new(&error.to_string()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sqlite::connect;

    fn create_event(id: u128, name: &str, date: &str) -> Event {
        Event::new(
            EventId::new(Uuid::from_u128(id)),
            name,
            date.parse().unwrap(),
            Some(Meters::new(21_097)),
            Some("under 1:45".to_string()),
            None,
        )
        .unwrap()
    }

    #[tokio::test]
    async fn saved_event_is_found_with_all_fields() {
        let repo = SqliteEventRepository::new(connect(":memory:").await.unwrap());
        let event = create_event(1, "Berlin Half", "2027-04-04");

        repo.save(&event).await.unwrap();

        assert_eq!(repo.find(event.id()).await.unwrap(), Some(event));
    }

    #[tokio::test]
    async fn find_returns_none_for_unknown_event() {
        let repo = SqliteEventRepository::new(connect(":memory:").await.unwrap());

        let found = repo.find(EventId::new(Uuid::from_u128(1))).await.unwrap();

        assert_eq!(found, None);
    }

    #[tokio::test]
    async fn list_returns_events_ordered_by_date() {
        let repo = SqliteEventRepository::new(connect(":memory:").await.unwrap());
        let later = create_event(1, "Berlin Half", "2027-04-04");
        let earlier = create_event(2, "Winter 10k", "2027-01-17");
        repo.save(&later).await.unwrap();
        repo.save(&earlier).await.unwrap();

        assert_eq!(repo.list().await.unwrap(), vec![earlier, later]);
    }

    #[tokio::test]
    async fn update_stores_changed_event() {
        let repo = SqliteEventRepository::new(connect(":memory:").await.unwrap());
        let mut event = create_event(1, "Berlin Half", "2027-04-04");
        repo.save(&event).await.unwrap();

        event.record_result("1:42:10");
        repo.update(&event).await.unwrap();

        assert_eq!(repo.find(event.id()).await.unwrap(), Some(event));
    }
}
