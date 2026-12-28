use std::fmt;

use uuid::Uuid;

use crate::{
    exercise::ExerciseId,
    set::{ActualSet, ExerciseResult, ExerciseSet},
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SessionExerciseId(Uuid);

impl SessionExerciseId {
    pub fn new(uuid: Uuid) -> Self {
        Self(uuid)
    }

    pub fn as_uuid(&self) -> Uuid {
        self.0
    }
}

impl fmt::Display for SessionExerciseId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Display for SessionExerciseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SessionExerciseError::NoSets => write!(f, "an exercise needs at least one set"),
            SessionExerciseError::SetNotFound => write!(f, "no set at this position"),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum SessionExerciseError {
    NoSets,
    SetNotFound,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SessionExercise {
    id: SessionExerciseId,
    exercise_id: ExerciseId,
    optional: bool,
    note: Option<String>,
    sets: Vec<ExerciseSet>,
    result: Option<ExerciseResult>,
    result_note: Option<String>,
}

impl SessionExercise {
    pub fn new(
        id: SessionExerciseId,
        exercise_id: ExerciseId,
        optional: bool,
        note: Option<String>,
        sets: Vec<ExerciseSet>,
    ) -> Result<Self, SessionExerciseError> {
        if sets.is_empty() {
            return Err(SessionExerciseError::NoSets);
        }

        Ok(Self {
            id,
            exercise_id,
            optional,
            note,
            sets,
            result: None,
            result_note: None,
        })
    }

    pub fn id(&self) -> SessionExerciseId {
        self.id
    }

    pub fn exercise_id(&self) -> ExerciseId {
        self.exercise_id
    }
    pub fn optional(&self) -> bool {
        self.optional
    }
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub fn sets(&self) -> &[ExerciseSet] {
        &self.sets
    }
    pub fn result(&self) -> Option<ExerciseResult> {
        self.result
    }
    pub fn result_note(&self) -> Option<&str> {
        self.result_note.as_deref()
    }

    pub fn record_set(
        &mut self,
        position: usize,
        actual_set: ActualSet,
    ) -> Result<(), SessionExerciseError> {
        let set = self
            .sets
            .get_mut(position)
            .ok_or(SessionExerciseError::SetNotFound)?;
        set.record(actual_set);
        Ok(())
    }

    pub fn record_result(&mut self, result: ExerciseResult, note: Option<String>) {
        self.result = Some(result);
        self.result_note = note;
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;
    use uuid::Uuid;

    use crate::prescription::{LoadTarget, Reps, RepsTarget, Side, Weight};

    use super::*;

    fn create_exercise_set(reps: u32, weight: u32) -> ExerciseSet {
        let side = Side::Both;
        let reps_target = RepsTarget::Fixed(NonZeroU32::new(reps).unwrap());
        let load_target = LoadTarget::Fixed(Weight::from_grams(weight));
        ExerciseSet::new(side, reps_target, load_target)
    }

    #[test]
    fn create_session_exercises_with_sets() {
        let session = SessionExercise::new(
            SessionExerciseId::new(Uuid::from_u128(20)),
            ExerciseId::new(Uuid::from_u128(40)),
            true,
            Some(String::from("Test")),
            vec![
                create_exercise_set(3, 100000),
                create_exercise_set(3, 10000),
            ],
        )
        .unwrap();

        assert_eq!(session.sets().len(), 2);
        assert!(session.result().is_none());
    }

    #[test]
    fn create_session_exercises_without_sets_fails() {
        let session = SessionExercise::new(
            SessionExerciseId::new(Uuid::from_u128(20)),
            ExerciseId::new(Uuid::from_u128(40)),
            true,
            Some(String::from("Test")),
            vec![],
        );
        assert_eq!(session, Err(SessionExerciseError::NoSets));
    }

    #[test]
    fn set_actual_result() {
        let mut session = SessionExercise::new(
            SessionExerciseId::new(Uuid::from_u128(20)),
            ExerciseId::new(Uuid::from_u128(40)),
            true,
            Some(String::from("Test")),
            vec![
                create_exercise_set(3, 100000),
                create_exercise_set(3, 10000),
            ],
        )
        .unwrap();

        let actual_set = ActualSet::new(Some(Reps::new(10)), Some(Weight::from_grams(10000)), None);
        session.record_set(1, actual_set).unwrap();

        assert_eq!(session.sets().get(1).unwrap().actual().unwrap(), actual_set);
        assert!(session.sets().first().unwrap().actual().is_none());
    }

    #[test]
    fn set_non_existing_actual_result() {
        let mut session = SessionExercise::new(
            SessionExerciseId::new(Uuid::from_u128(20)),
            ExerciseId::new(Uuid::from_u128(40)),
            true,
            Some(String::from("Test")),
            vec![
                create_exercise_set(3, 100000),
                create_exercise_set(3, 10000),
            ],
        )
        .unwrap();

        let actual_set = ActualSet::new(Some(Reps::new(10)), Some(Weight::from_grams(10000)), None);

        assert_eq!(
            session.record_set(2, actual_set),
            Err(SessionExerciseError::SetNotFound)
        );
    }

    #[test]
    fn set_notes_and_result() {
        let mut session = SessionExercise::new(
            SessionExerciseId::new(Uuid::from_u128(20)),
            ExerciseId::new(Uuid::from_u128(40)),
            true,
            Some(String::from("Test")),
            vec![
                create_exercise_set(3, 100000),
                create_exercise_set(3, 10000),
            ],
        )
        .unwrap();

        session.record_result(ExerciseResult::AsPlanned, Some(String::from("Heavy")));
        assert_eq!(session.result(), Some(ExerciseResult::AsPlanned));
        assert_eq!(session.result_note(), Some("Heavy"));
        assert_eq!(session.note(), Some("Test"));
    }
}
