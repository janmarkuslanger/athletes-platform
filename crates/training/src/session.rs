pub mod endurance;
pub mod exercise;
use crate::discipline::DisciplineId;
pub use endurance::{EnduranceDetails, EnduranceDetailsError};
pub use exercise::{SessionExercise, SessionExerciseError};
use jiff::civil::Date;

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

#[derive(Debug, Clone, PartialEq)]
pub struct Session {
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
        date: Date,
        form: SessionForm,
        discipline: Option<DisciplineId>,
        source: SessionSource,
        title: Option<String>,
        note: Option<String>,
        exercises: Vec<SessionExercise>,
    ) -> Result<Self, SessionError> {
        let is_rest = matches!(form, SessionForm::Rest);

        if is_rest && discipline.is_some() {
            return Err(SessionError::RestWithDiscipline);
        }

        if !is_rest && discipline.is_none() {
            return Err(SessionError::MissingDiscipline);
        }

        if !matches!(form, SessionForm::Sets) && !exercises.is_empty() {
            return Err(SessionError::ExercisesNotAllowed);
        }

        Ok(Self {
            date,
            form,
            discipline,
            source,
            title,
            note,
            exercises,
            status: SessionStatus::Planned,
        })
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

    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    pub fn exercises(&self) -> &[SessionExercise] {
        &self.exercises
    }

    pub fn status(&self) -> SessionStatus {
        self.status
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        exercise::ExerciseId,
        prescription::{LoadTarget, RepsTarget, Side},
        set::ExerciseSet,
    };
    use uuid::Uuid;

    use super::*;

    #[test]
    fn fails_when_rest_and_discipline() {
        let session = Session::new(
            Date::constant(2026, 12, 10),
            SessionForm::Rest,
            Some(DisciplineId::new(Uuid::from_u128_le(20))),
            SessionSource::Own,
            None,
            None,
            vec![],
        );
        assert_eq!(session, Err(SessionError::RestWithDiscipline));
    }

    #[test]
    fn fails_when_sportday_and_no_discipline() {
        let session = Session::new(
            Date::constant(2026, 12, 10),
            SessionForm::Free,
            None,
            SessionSource::Own,
            None,
            None,
            vec![],
        );
        assert_eq!(session, Err(SessionError::MissingDiscipline));
    }

    #[test]
    fn does_not_need_discipline_when_rest() {
        let session = Session::new(
            Date::constant(2026, 12, 10),
            SessionForm::Rest,
            None,
            SessionSource::Own,
            None,
            None,
            vec![],
        );
        assert!(session.is_ok());
    }

    #[test]
    fn fails_when_no_sets_and_exercises() {
        let session = Session::new(
            Date::constant(2026, 12, 10),
            SessionForm::Free,
            Some(DisciplineId::new(Uuid::from_u128(100))),
            SessionSource::Own,
            None,
            None,
            vec![
                SessionExercise::new(
                    ExerciseId::new(Uuid::from_u128(10)),
                    true,
                    None,
                    vec![ExerciseSet::new(
                        Side::Both,
                        RepsTarget::Amrap,
                        LoadTarget::Bodyweight,
                    )],
                )
                .unwrap(),
            ],
        );
        assert_eq!(session, Err(SessionError::ExercisesNotAllowed));
    }

    #[test]
    fn getters_working() {
        let date = Date::constant(2026, 12, 10);
        let discipline = Some(DisciplineId::new(Uuid::from_u128(100)));

        let session = Session::new(
            date,
            SessionForm::Sets,
            discipline,
            SessionSource::Own,
            Some("Test".to_string()),
            Some("Notes".to_string()),
            vec![
                SessionExercise::new(
                    ExerciseId::new(Uuid::from_u128(10)),
                    true,
                    None,
                    vec![ExerciseSet::new(
                        Side::Both,
                        RepsTarget::Amrap,
                        LoadTarget::Bodyweight,
                    )],
                )
                .unwrap(),
            ],
        )
        .unwrap();
        assert_eq!(session.date(), date);
        assert_eq!(session.discipline(), discipline);
        assert_eq!(session.exercises().len(), 1);
        assert_eq!(session.title(), Some("Test"));
        assert_eq!(session.note(), Some("Notes"));
        assert_eq!(session.form(), &SessionForm::Sets);
        assert_eq!(session.source(), SessionSource::Own);
        assert_eq!(session.status(), SessionStatus::Planned);
    }
}
