use crate::prescription::{Meters, Seconds};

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
    use super::*;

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
