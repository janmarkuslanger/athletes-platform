use crate::discipline::{DisciplineName, DisciplineNameError};
use crate::event::EventId;
use crate::exercise::{ExerciseId, ExerciseName, ExerciseNameError};
use crate::repository::RepositoryError;
use crate::session::{SessionError, SessionExerciseError, SessionExerciseId, SessionId};
use crate::training_week::TrainingWeekError;
use crate::week::IsoWeek;
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum TrainingError {
    InvalidExerciseName(ExerciseNameError),
    Repository(RepositoryError),
    DuplicateExerciseName(ExerciseName),
    InvalidDisciplineName(DisciplineNameError),
    DuplicateDisciplineName(DisciplineName),
    WeekAlreadyExists(IsoWeek),
    WeekNotFound(IsoWeek),
    TrainingWeek(TrainingWeekError),
    SessionNotFound(SessionId),
    Session(SessionError),
    ExerciseNotFound(ExerciseId),
    SessionExercise(SessionExerciseError),
    SessionExerciseNotFound(SessionExerciseId),
    EventNotFound(EventId),
}

impl fmt::Display for TrainingError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TrainingError::InvalidExerciseName(error) => {
                write!(f, "invalid exercise name: {}", error)
            }
            TrainingError::Repository(error) => {
                write!(f, "{}", error)
            }
            TrainingError::DuplicateExerciseName(name) => {
                write!(f, "exercise already exists: {}", name.as_str())
            }
            TrainingError::InvalidDisciplineName(error) => {
                write!(f, "invalid discipline name: {}", error)
            }
            TrainingError::DuplicateDisciplineName(name) => {
                write!(f, "discipline already exists: {}", name.as_str())
            }
            TrainingError::WeekAlreadyExists(week) => {
                write!(f, "week already exists: {}", week)
            }
            TrainingError::WeekNotFound(week) => {
                write!(f, "week not found: {}", week)
            }
            TrainingError::TrainingWeek(error) => {
                write!(f, "{}", error)
            }
            TrainingError::SessionNotFound(session_id) => {
                write!(f, "session not found: {}", session_id)
            }
            TrainingError::ExerciseNotFound(id) => {
                write!(f, "exercise not found: {}", id)
            }
            TrainingError::Session(error) => {
                write!(f, "{}", error)
            }
            TrainingError::SessionExercise(error) => {
                write!(f, "{}", error)
            }
            TrainingError::SessionExerciseNotFound(id) => {
                write!(f, "session exercise not found: {}", id)
            }
            TrainingError::EventNotFound(id) => {
                write!(f, "event not found: {}", id)
            }
        }
    }
}

impl From<ExerciseNameError> for TrainingError {
    fn from(error: ExerciseNameError) -> Self {
        Self::InvalidExerciseName(error)
    }
}

impl From<RepositoryError> for TrainingError {
    fn from(error: RepositoryError) -> Self {
        Self::Repository(error)
    }
}

impl From<DisciplineNameError> for TrainingError {
    fn from(error: DisciplineNameError) -> Self {
        Self::InvalidDisciplineName(error)
    }
}

impl From<TrainingWeekError> for TrainingError {
    fn from(error: TrainingWeekError) -> Self {
        Self::TrainingWeek(error)
    }
}

impl From<SessionError> for TrainingError {
    fn from(error: SessionError) -> Self {
        Self::Session(error)
    }
}

impl From<SessionExerciseError> for TrainingError {
    fn from(error: SessionExerciseError) -> Self {
        Self::SessionExercise(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_invalid_name_error_message() {
        assert_eq!(
            TrainingError::InvalidExerciseName(ExerciseNameError::Empty).to_string(),
            format!("invalid exercise name: {}", ExerciseNameError::Empty),
        )
    }

    #[test]
    fn repository_error_message_is_passed_through() {
        assert_eq!(
            TrainingError::Repository(RepositoryError::new("database is busy")).to_string(),
            format!("repository error: {}", "database is busy"),
        )
    }

    #[test]
    fn display_duplicated_name_error_message() {
        assert_eq!(
            TrainingError::DuplicateExerciseName(ExerciseName::new("Deadlift").unwrap())
                .to_string(),
            "exercise already exists: Deadlift",
        )
    }
}
