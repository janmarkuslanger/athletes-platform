use crate::{
    event::{Event, EventId},
    repository::RepositoryError,
};

pub trait EventRepository {
    fn list(&self) -> impl Future<Output = Result<Vec<Event>, RepositoryError>> + Send;
    fn find(
        &self,
        id: EventId,
    ) -> impl Future<Output = Result<Option<Event>, RepositoryError>> + Send;
    fn save(&self, event: &Event) -> impl Future<Output = Result<(), RepositoryError>> + Send;
    fn update(&self, event: &Event) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
