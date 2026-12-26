use crate::{discipline::Discipline, repository::RepositoryError};

pub trait DisciplineRepository {
    fn list(&self) -> impl Future<Output = Result<Vec<Discipline>, RepositoryError>> + Send;
    fn save(
        &self,
        discipline: &Discipline,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
