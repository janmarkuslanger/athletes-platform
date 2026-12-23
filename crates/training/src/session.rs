use crate::{
    exercise::ExerciseId,
    prescription::{Meters, Seconds},
    set::{ActualSet, ExerciseResult, ExerciseSet},
};

#[derive(Debug, PartialEq)]
pub enum SessionExerciseError {
    NoSets,
    SetNotFound,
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

#[derive(Debug, PartialEq)]
pub enum EnduranceDetailsError {
    MinAboveMax,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnduranceDetails {
    kind: Option<String>,
    distance_min: Option<Meters>,
    distance_max: Option<Meters>,
    duration: Option<Seconds>,
    zone: Option<String>,
    indoor: bool,
}

impl EnduranceDetails {
    pub fn new(
        kind: Option<String>,
        distance_min: Option<Meters>,
        distance_max: Option<Meters>,
        duration: Option<Seconds>,
        zone: Option<String>,
        indoor: bool,
    ) -> Result<Self, EnduranceDetailsError> {
        if let (Some(min), Some(max)) = (distance_min, distance_max)
            && min > max
        {
            return Err(EnduranceDetailsError::MinAboveMax);
        }

        Ok(Self {
            kind,
            distance_min,
            distance_max,
            duration,
            zone,
            indoor,
        })
    }

    pub fn kind(&self) -> Option<&str> {
        self.kind.as_deref()
    }

    pub fn distance_min(&self) -> Option<Meters> {
        self.distance_min
    }

    pub fn distance_max(&self) -> Option<Meters> {
        self.distance_max
    }

    pub fn duration(&self) -> Option<Seconds> {
        self.duration
    }

    pub fn zone(&self) -> Option<&str> {
        self.zone.as_deref()
    }

    pub fn indoor(&self) -> bool {
        self.indoor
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

    #[test]
    fn set_actual_result() {
        let mut session = SessionExercise::new(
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

    #[test]
    fn create_valid_run_details() {
        let runs = vec![
            EnduranceDetails::new(
                Some("Easy".to_string()),
                Some(Meters::new(5)),
                Some(Meters::new(7)),
                None,
                None,
                true,
            ),
            EnduranceDetails::new(
                Some("Easy".to_string()),
                Some(Meters::new(5)),
                Some(Meters::new(5)),
                None,
                None,
                true,
            ),
            EnduranceDetails::new(
                Some("Easy".to_string()),
                None,
                Some(Meters::new(5)),
                None,
                None,
                true,
            ),
        ];

        for run in runs {
            assert!(run.is_ok());
        }
    }

    #[test]
    fn create_invalid_run_details() {
        let run = EnduranceDetails::new(
            Some("Easy".to_string()),
            Some(Meters::new(7)),
            Some(Meters::new(5)),
            None,
            None,
            true,
        );

        assert_eq!(run, Err(EnduranceDetailsError::MinAboveMax));
    }

    #[test]
    fn create_endurance_details_with_seconds() {
        let run = EnduranceDetails::new(
            Some("Easy".to_string()),
            None,
            None,
            Some(Seconds::new(2700)),
            None,
            true,
        );

        assert_eq!(run.unwrap().duration(), Some(Seconds::new(2700)));
    }
}
