use std::fmt;

use crate::{session::Session, week::IsoWeek};

#[derive(Debug, PartialEq)]
pub enum TrainingWeekError {
    SessionOutsideWeek,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TrainingWeek {
    week: IsoWeek,
    notes: Option<String>,
    sessions: Vec<Session>,
}

impl TrainingWeek {
    pub fn new(week: IsoWeek, notes: Option<String>) -> Self {
        Self {
            week,
            notes,
            sessions: Vec::new(),
        }
    }

    pub fn week(&self) -> IsoWeek {
        self.week
    }

    pub fn update_notes(&mut self, notes: Option<String>) {
        self.notes = notes;
    }

    pub fn notes(&self) -> Option<&str> {
        self.notes.as_deref()
    }

    pub fn sessions(&self) -> &[Session] {
        &self.sessions
    }

    pub fn add_session(&mut self, session: Session) -> Result<(), TrainingWeekError> {
        if !self.week.contains(session.date()) {
            return Err(TrainingWeekError::SessionOutsideWeek);
        }

        self.sessions.push(session);
        Ok(())
    }
}

impl fmt::Display for TrainingWeekError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TrainingWeekError::SessionOutsideWeek => {
                write!(f, "session date lies outside its week")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use jiff::civil::Date;
    use uuid::Uuid;

    use crate::session::{SessionForm, SessionId, SessionSource};

    use super::*;

    #[test]
    fn create_empty_week_and_add_session() {
        let mut week = TrainingWeek::new(IsoWeek::new(2028, 1).unwrap(), None);
        assert!(week.sessions().is_empty());

        let session = Session::new(
            SessionId::new(Uuid::from_u128(1)),
            Date::constant(2028, 1, 5),
            SessionForm::Rest,
            None,
            SessionSource::Own,
            None,
            None,
        )
        .unwrap();

        week.add_session(session).unwrap();
        assert_eq!(week.sessions().len(), 1);
    }

    #[test]
    fn create_empty_week_and_add_session_outside_of_week_fails() {
        let mut week = TrainingWeek::new(IsoWeek::new(2028, 1).unwrap(), None);
        assert!(week.sessions().is_empty());

        let session = Session::new(
            SessionId::new(Uuid::from_u128(1)),
            Date::constant(2028, 1, 1),
            SessionForm::Rest,
            None,
            SessionSource::Own,
            None,
            None,
        )
        .unwrap();

        assert_eq!(
            week.add_session(session),
            Err(TrainingWeekError::SessionOutsideWeek)
        );
        assert_eq!(week.sessions().len(), 0);
    }

    #[test]
    fn create_empty_week() {
        let week = TrainingWeek::new(IsoWeek::new(2028, 10).unwrap(), None);
        assert!(week.sessions().is_empty());
    }
}
