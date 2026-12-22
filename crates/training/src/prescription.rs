use std::num::{NonZeroU8, NonZeroU32};

use crate::exercise::ExerciseId;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weight(u32);

impl Weight {
    pub fn from_grams(grams: u32) -> Self {
        Self(grams)
    }

    pub fn grams(&self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Meters(u32);

impl Meters {
    pub fn new(meters: u32) -> Self {
        Self(meters)
    }

    pub fn meters(&self) -> u32 {
        self.0
    }
}

#[derive(Debug, PartialEq)]
pub enum RepRangeError {
    MinNotBelowMax,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct RepRange {
    min: NonZeroU32,
    max: NonZeroU32,
}

impl RepRange {
    pub fn new(min: NonZeroU32, max: NonZeroU32) -> Result<Self, RepRangeError> {
        if min >= max {
            return Err(RepRangeError::MinNotBelowMax);
        }

        Ok(Self { min, max })
    }

    pub fn min(&self) -> NonZeroU32 {
        self.min
    }

    pub fn max(&self) -> NonZeroU32 {
        self.max
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reps(u32);

impl Reps {
    pub fn new(reps: u32) -> Self {
        Self(reps)
    }

    pub fn reps(&self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seconds(u32);

impl Seconds {
    pub fn new(seconds: u32) -> Self {
        Self(seconds)
    }

    pub fn seconds(&self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RepsTarget {
    Fixed(NonZeroU32),
    Range(RepRange),
    Max,
    Amrap,
    Hold { seconds: NonZeroU32 },
    Complex { reps: NonZeroU32, scheme: String },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LoadTarget {
    Fixed(Weight),
    Percent {
        percent: NonZeroU8,
        of: ExerciseId,
        weight: Option<Weight>,
    },
    ByFeel {
        cap: Option<Weight>,
    },
    Bodyweight,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Side {
    Left,
    Right,
    Both,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_correct_weight() {
        let weight = Weight::from_grams(67);
        assert_eq!(weight.grams(), 67);
    }

    #[test]
    fn reps_range_is_valid() {
        let rep_range =
            RepRange::new(NonZeroU32::new(1).unwrap(), NonZeroU32::new(8).unwrap()).unwrap();

        assert_eq!(rep_range.min(), NonZeroU32::new(1).unwrap());
        assert_eq!(rep_range.max(), NonZeroU32::new(8).unwrap());
    }

    #[test]
    fn reps_range_is_invalid() {
        let rep_range = RepRange::new(NonZeroU32::new(8).unwrap(), NonZeroU32::new(5).unwrap());
        assert_eq!(rep_range, Err(RepRangeError::MinNotBelowMax));

        let rep_range = RepRange::new(NonZeroU32::new(8).unwrap(), NonZeroU32::new(8).unwrap());
        assert_eq!(rep_range, Err(RepRangeError::MinNotBelowMax));
    }
}
