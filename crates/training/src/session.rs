pub mod endurance;
pub mod exercise;
use std::fmt;

use crate::discipline::DisciplineId;
pub use endurance::{EnduranceDetails, EnduranceDetailsError};
pub use exercise::{SessionExercise, SessionExerciseError, SessionExerciseId};
use jiff::civil::Date;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SessionId(Uuid);

impl SessionId {
    pub fn new(uuid: Uuid) -> Self {
        Self(uuid)
    }

    pub fn as_uuid(&self) -> Uuid {
        self.0
    }
}

impl fmt::Display for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SessionSource {
    Own,
    External,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SessionStatus {
    Planned,
    Done,
    Skipped,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SessionForm {
    Sets,
    Endurance(EnduranceDetails),
    Free,
    Rest,
}

#[derive(Debug, PartialEq)]
pub enum SessionError {
    RestWithDiscipline,
    MissingDiscipline,
    ExercisesNotAllowed,
}

impl fmt::Display for SessionError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::ExercisesNotAllowed => write!(f, "only sessions with sets can have exercises"),
            Self::MissingDiscipline => {
                write!(f, "a session needs a discipline unless it is a rest day")
            }
            Self::RestWithDiscipline => write!(f, "a rest day has no discipline"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Session {
    id: SessionId,
    date: Date,
    form: SessionForm,
    discipline: Option<DisciplineId>,
    source: SessionSource,
    title: Option<String>,
    status: SessionStatus,
    note: Option<String>,
    exercises: Vec<SessionExercise>,
}

impl Session {
    pub fn new(
        id: SessionId,
        date: Date,
        form: SessionForm,
        discipline: Option<DisciplineId>,
        source: SessionSource,
        title: Option<String>,
        note: Option<String>,
    ) -> Result<Self, SessionError> {
        let is_rest = matches!(form, SessionForm::Rest);

        if is_rest && discipline.is_some() {
            return Err(SessionError::RestWithDiscipline);
        }

        if !is_rest && discipline.is_none() {
            return Err(SessionError::MissingDiscipline);
        }

        Ok(Self {
            id,
            date,
            form,
            discipline,
            source,
            title,
            note,
            exercises: Vec::new(),
            status: SessionStatus::Planned,
        })
    }

    pub fn add_exercise(&mut self, exercise: SessionExercise) -> Result<(), SessionError> {
        if !matches!(self.form, SessionForm::Sets) {
            return Err(SessionError::ExercisesNotAllowed);
        }

        self.exercises.push(exercise);
        Ok(())
    }

    pub fn id(&self) -> SessionId {
        self.id
    }

    pub fn date(&self) -> Date {
        self.date
    }

    pub fn form(&self) -> &SessionForm {
        &self.form
    }

    pub fn discipline(&self) -> Option<DisciplineId> {
        self.discipline
    }

    pub fn source(&self) -> SessionSource {
        self.source
    }

    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    pub fn update_note(&mut self, note: Option<String>) {
        self.note = note;
    }

    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    pub fn exercises(&self) -> &[SessionExercise] {
        &self.exercises
    }

    pub fn status(&self) -> SessionStatus {
        self.status
    }

    pub fn set_status(&mut self, status: SessionStatus) {
        self.status = status;
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use crate::{
        exercise::ExerciseId,
        prescription::{LoadTarget, RepsTarget, Side},
        set::ExerciseSet,
    };

    use super::*;

    fn create_exercise() -> SessionExercise {
        SessionExercise::new(
            SessionExerciseId::new(Uuid::from_u128(20)),
            ExerciseId::new(Uuid::from_u128(10)),
            true,
            None,
            vec![ExerciseSet::new(
                Side::Both,
                RepsTarget::Amrap,
                LoadTarget::Bodyweight,
            )],
        )
        .unwrap()
    }

    #[test]
    fn fails_when_rest_and_discipline() {
        let session = Session::new(
            SessionId::new(Uuid::from_u128(1)),
            Date::constant(2026, 12, 10),
            SessionForm::Rest,
            Some(DisciplineId::new(Uuid::from_u128_le(20))),
            SessionSource::Own,
            None,
            None,
        );
        assert_eq!(session, Err(SessionError::RestWithDiscipline));
    }

    #[test]
    fn fails_when_sportday_and_no_discipline() {
        let session = Session::new(
            SessionId::new(Uuid::from_u128(1)),
            Date::constant(2026, 12, 10),
            SessionForm::Free,
            None,
            SessionSource::Own,
            None,
            None,
        );
        assert_eq!(session, Err(SessionError::MissingDiscipline));
    }

    #[test]
    fn does_not_need_discipline_when_rest() {
        let session = Session::new(
            SessionId::new(Uuid::from_u128(1)),
            Date::constant(2026, 12, 10),
            SessionForm::Rest,
            None,
            SessionSource::Own,
            None,
            None,
        );
        assert!(session.is_ok());
    }

    #[test]
    fn fails_when_no_sets_and_exercises() {
        let mut session = Session::new(
            SessionId::new(Uuid::from_u128(1)),
            Date::constant(2026, 12, 10),
            SessionForm::Free,
            Some(DisciplineId::new(Uuid::from_u128(100))),
            SessionSource::Own,
            None,
            None,
        )
        .unwrap();

        let result = session.add_exercise(create_exercise());

        assert_eq!(result, Err(SessionError::ExercisesNotAllowed));
    }

    #[test]
    fn getters_working() {
        let date = Date::constant(2026, 12, 10);
        let discipline = Some(DisciplineId::new(Uuid::from_u128(100)));
        let id = SessionId::new(Uuid::from_u128(1));

        let session = Session::new(
            id,
            date,
            SessionForm::Sets,
            discipline,
            SessionSource::Own,
            Some("Test".to_string()),
            Some("Notes".to_string()),
        )
        .unwrap();
        assert_eq!(session.id(), id);
        assert_eq!(session.date(), date);
        assert_eq!(session.discipline(), discipline);
        assert_eq!(session.exercises().len(), 0);
        assert_eq!(session.title(), Some("Test"));
        assert_eq!(session.note(), Some("Notes"));
        assert_eq!(session.form(), &SessionForm::Sets);
        assert_eq!(session.source(), SessionSource::Own);
        assert_eq!(session.status(), SessionStatus::Planned);
    }

    #[test]
    fn add_exercise_adds_an_exercise() {
        let date = Date::constant(2026, 12, 10);
        let discipline = Some(DisciplineId::new(Uuid::from_u128(100)));
        let id = SessionId::new(Uuid::from_u128(1));

        let mut session = Session::new(
            id,
            date,
            SessionForm::Sets,
            discipline,
            SessionSource::Own,
            Some("Test".to_string()),
            Some("Notes".to_string()),
        )
        .unwrap();
        assert_eq!(session.exercises().len(), 0);

        session.add_exercise(create_exercise()).unwrap();
        assert_eq!(session.exercises().len(), 1);
    }
}
