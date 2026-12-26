use jiff::civil::Date;

use crate::{
    exercise::ExerciseId,
    prescription::{Side, Weight},
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MaxKind {
    OneRepMax,
    TrainingMax,
    WorkingWeight,
}

#[derive(Debug, PartialEq)]
pub enum MaxEntryError {
    MissingLoad,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MaxEntry {
    exercise_id: ExerciseId,
    kind: MaxKind,
    side: Side,
    load: Option<Weight>,
    recorded_on: Date,
    note: Option<String>,
}

impl MaxEntry {
    pub fn new(
        exercise_id: ExerciseId,
        kind: MaxKind,
        side: Side,
        load: Option<Weight>,
        recorded_on: Date,
        note: Option<String>,
    ) -> Result<Self, MaxEntryError> {
        let needs_load = matches!(kind, MaxKind::OneRepMax | MaxKind::TrainingMax);

        if needs_load && load.is_none() {
            return Err(MaxEntryError::MissingLoad);
        }

        Ok(Self {
            exercise_id,
            kind,
            side,
            load,
            recorded_on,
            note,
        })
    }

    pub fn exercise_id(&self) -> ExerciseId {
        self.exercise_id
    }

    pub fn kind(&self) -> MaxKind {
        self.kind
    }

    pub fn side(&self) -> Side {
        self.side
    }

    pub fn load(&self) -> Option<Weight> {
        self.load
    }

    pub fn recorded_on(&self) -> Date {
        self.recorded_on
    }

    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    #[test]
    fn one_rep_without_load_fails() {
        let entry = MaxEntry::new(
            ExerciseId::new(Uuid::from_u128(10)),
            MaxKind::OneRepMax,
            Side::Both,
            None,
            Date::constant(2019, 10, 10),
            None,
        );
        assert_eq!(entry, Err(MaxEntryError::MissingLoad));
    }

    #[test]
    fn one_rep_with_load() {
        let entry = MaxEntry::new(
            ExerciseId::new(Uuid::from_u128(10)),
            MaxKind::OneRepMax,
            Side::Both,
            Some(Weight::from_grams(9878787)),
            Date::constant(2019, 10, 10),
            None,
        )
        .unwrap();
        assert_eq!(entry.load(), Some(Weight::from_grams(9878787)));
    }
}
