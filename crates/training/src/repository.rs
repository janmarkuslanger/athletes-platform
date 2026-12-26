pub mod discipline;
pub mod event;
pub mod exercise;
pub mod max;
pub mod session;
pub mod week;
pub use discipline::DisciplineRepository;
pub use event::EventRepository;
pub use exercise::ExerciseRepository;
pub use max::MaxRepository;
pub use session::SessionRepository;
use std::fmt;
pub use week::WeekRepository;

#[derive(Debug, PartialEq)]
pub struct RepositoryError {
    message: String,
}

impl RepositoryError {
    pub fn new(message: &str) -> Self {
        Self {
            message: message.to_string(),
        }
    }
}

impl std::error::Error for RepositoryError {}

impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "repository error: {}", self.message)
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn display_correct_error_message() {
        let message = "database is locked";
        assert_eq!(
            RepositoryError::new(message).to_string(),
            format!("repository error: {}", message)
        )
    }
}
