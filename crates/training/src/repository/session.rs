use crate::{
    repository::RepositoryError,
    session::{Session, SessionExercise, SessionExerciseId, SessionId},
    week::IsoWeek,
};

pub trait SessionRepository {
    fn find_session(
        &self,
        id: SessionId,
    ) -> impl Future<Output = Result<Option<Session>, RepositoryError>> + Send;
    fn add_session(
        &self,
        week: IsoWeek,
        session: &Session,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
    fn update_session(
        &self,
        session: &Session,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
    fn remove_session(
        &self,
        id: SessionId,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
    fn find_exercise(
        &self,
        exercise_id: SessionExerciseId,
    ) -> impl Future<Output = Result<Option<SessionExercise>, RepositoryError>> + Send;
    fn add_exercise(
        &self,
        id: SessionId,
        exercise: &SessionExercise,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
    fn update_exercise(
        &self,
        exercise: &SessionExercise,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
    fn remove_exercise(
        &self,
        exercise_id: SessionExerciseId,
    ) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}
