use crate::exercise::Exercise;
use crate::repository::RepositoryError;

pub trait ExerciseRepository {
    fn list(&self) -> impl Future<Output = Result<Vec<Exercise>, RepositoryError>> + Send;
    fn save(&self, exercise: &Exercise)
    -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
