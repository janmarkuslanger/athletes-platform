use crate::prescription::{LoadTarget, Reps, RepsTarget, Seconds, Side, Weight};

#[derive(Debug, Clone, PartialEq)]
pub struct ExerciseSet {
    side: Side,
    reps_target: RepsTarget,
    load_target: LoadTarget,
    actual: Option<ActualSet>,
}

impl ExerciseSet {
    pub fn new(side: Side, reps_target: RepsTarget, load_target: LoadTarget) -> Self {
        Self {
            side,
            reps_target,
            load_target,
            actual: None,
        }
    }

    pub fn side(&self) -> Side {
        self.side
    }

    pub fn reps_target(&self) -> &RepsTarget {
        &self.reps_target
    }

    pub fn load_target(&self) -> LoadTarget {
        self.load_target
    }

    pub fn record(&mut self, actual_set: ActualSet) {
        self.actual = Some(actual_set);
    }

    pub fn actual(&self) -> Option<ActualSet> {
        self.actual
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActualSet {
    reps: Option<Reps>,
    hold: Option<Seconds>,
    weight: Option<Weight>,
}

impl ActualSet {
    pub fn new(reps: Option<Reps>, weight: Option<Weight>, hold: Option<Seconds>) -> Self {
        Self { reps, hold, weight }
    }

    pub fn reps(&self) -> Option<Reps> {
        self.reps
    }

    pub fn weight(&self) -> Option<Weight> {
        self.weight
    }

    pub fn hold(&self) -> Option<Seconds> {
        self.hold
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExerciseResult {
    Failed,
    AsPlanned,
    Skipped,
    Changed,
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use crate::prescription::Weight;

    use super::*;

    #[test]
    fn handle_valid_set() {
        let side = Side::Both;
        let reps_target = RepsTarget::Fixed(NonZeroU32::new(3).unwrap());
        let load_target = LoadTarget::Fixed(Weight::from_grams(65000));

        let exercise_set = ExerciseSet::new(side, reps_target.clone(), load_target);

        assert_eq!(exercise_set.load_target(), load_target);
        assert_eq!(exercise_set.side(), side);
        assert_eq!(exercise_set.reps_target(), &reps_target);
    }

    #[test]
    fn create_exercise_and_add_actual_exercise() {
        let side = Side::Both;
        let reps_target = RepsTarget::Fixed(NonZeroU32::new(3).unwrap());
        let load_target = LoadTarget::Fixed(Weight::from_grams(65000));
        let mut exercise_set = ExerciseSet::new(side, reps_target.clone(), load_target);

        assert!(exercise_set.actual().is_none());

        let reps = Reps::new(2);
        let weight = Weight::from_grams(65000);

        let actual_set = ActualSet::new(Some(reps), Some(weight), None);
        exercise_set.record(actual_set);

        assert_eq!(exercise_set.actual(), Some(actual_set));
    }

    #[test]
    fn create_exercise_with_weight_and_add_actual_exercise() {
        let side = Side::Both;
        let reps_target = RepsTarget::Fixed(NonZeroU32::new(3).unwrap());
        let load_target = LoadTarget::Fixed(Weight::from_grams(65000));
        let mut exercise_set = ExerciseSet::new(side, reps_target.clone(), load_target);

        assert!(exercise_set.actual().is_none());

        let weight = Weight::from_grams(65000);

        let actual_set = ActualSet::new(None, Some(weight), None);
        exercise_set.record(actual_set);

        assert_eq!(exercise_set.actual(), Some(actual_set));
    }
}
