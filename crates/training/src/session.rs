use crate::{
    exercise::ExerciseId,
    set::{ExerciseResult, ExerciseSet},
};

#[derive(Debug, PartialEq)]
pub enum SessionExerciseError {
    NoSets,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SessionExercise {
    exercise_id: ExerciseId,
    optional: bool,
    note: Option<String>,
    sets: Vec<ExerciseSet>,
    result: Option<ExerciseResult>,
    result_note: Option<String>,
}

impl SessionExercise {
    pub fn new(
        exercise_id: ExerciseId,
        optional: bool,
        note: Option<String>,
        sets: Vec<ExerciseSet>,
    ) -> Result<Self, SessionExerciseError> {
        if sets.is_empty() {
            return Err(SessionExerciseError::NoSets);
        }

        Ok(Self {
            exercise_id,
            optional,
            note,
            sets,
            result: None,
            result_note: None,
        })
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
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;
    use uuid::Uuid;

    use crate::prescription::{LoadTarget, RepsTarget, Side, Weight};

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
            ExerciseId::new(Uuid::from_u128(40)),
            true,
            Some(String::from("Test")),
            vec![],
        );
        assert_eq!(session, Err(SessionExerciseError::NoSets));
    }
}
