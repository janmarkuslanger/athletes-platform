use crate::prescription::{LoadTarget, RepsTarget, Side};

#[derive(Debug, Clone, PartialEq)]
pub struct ExerciseSet {
    side: Side,
    reps_target: RepsTarget,
    load_target: LoadTarget,
}

impl ExerciseSet {
    pub fn new(side: Side, reps_target: RepsTarget, load_target: LoadTarget) -> Self {
        Self {
            side,
            reps_target,
            load_target,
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
}
