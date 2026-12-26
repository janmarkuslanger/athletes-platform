use crate::{exercise::ExerciseId, max_entry::MaxEntry, repository::RepositoryError};

pub trait MaxRepository {
    fn record(&self, entry: &MaxEntry) -> impl Future<Output = Result<(), RepositoryError>> + Send;
    fn current(
        &self,
        exercise_id: ExerciseId,
    ) -> impl Future<Output = Result<Vec<MaxEntry>, RepositoryError>> + Send;
    fn history(
        &self,
        exercise_id: ExerciseId,
    ) -> impl Future<Output = Result<Vec<MaxEntry>, RepositoryError>> + Send;
}
