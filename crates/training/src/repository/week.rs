use crate::{repository::RepositoryError, training_week::TrainingWeek, week::IsoWeek};

pub trait WeekRepository {
    fn find_week(
        &self,
        week: IsoWeek,
    ) -> impl Future<Output = Result<Option<TrainingWeek>, RepositoryError>> + Send;
    fn save_week(
        &self,
        week: &TrainingWeek,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
    fn update_week_notes(
        &self,
        week: IsoWeek,
        note: Option<&str>,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
