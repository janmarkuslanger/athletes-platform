use jiff::civil::{Date, ISOWeekDate, Weekday};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IsoWeek {
    year: i16,
    week: i8,
}

#[derive(Debug, PartialEq)]
pub enum IsoWeekError {
    Invalid,
}

impl IsoWeek {
    pub fn new(year: i16, week: i8) -> Result<Self, IsoWeekError> {
        ISOWeekDate::new(year, week, Weekday::Monday).map_err(|_| IsoWeekError::Invalid)?;
        Ok(Self { week, year })
    }

    pub fn contains(&self, date: Date) -> bool {
        let iso = date.iso_week_date();
        if self.year == iso.year() && self.week == iso.week() {
            return true;
        }

        false
    }

    pub fn year(&self) -> i16 {
        self.year
    }

    pub fn week(&self) -> i8 {
        self.week
    }
}

impl fmt::Display for IsoWeek {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}-W{:02}", self.year, self.week)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jiff::civil::date;

    #[test]
    fn creating_weeks_without_monday_fails() {
        assert_eq!(IsoWeek::new(2026, 0), Err(IsoWeekError::Invalid));
        assert_eq!(IsoWeek::new(2026, 55), Err(IsoWeekError::Invalid));
    }

    #[test]
    fn creating_weeks_with_mondays_success() {
        let week = IsoWeek::new(2026, 1).unwrap();
        assert_eq!(week.week(), 1);
        assert_eq!(week.year(), 2026);
    }

    #[test]
    fn week_53_exists_only_in_long_years() {
        let long_year = IsoWeek::new(2026, 53);
        let short_year = IsoWeek::new(2025, 53);
        assert!(long_year.is_ok());
        assert!(short_year.is_err());
    }

    #[test]
    fn contains_returns_correct_result() {
        assert!(IsoWeek::new(2026, 50).unwrap().contains(date(2026, 12, 11)));
        assert!(IsoWeek::new(2026, 53).unwrap().contains(date(2027, 1, 1)));
        assert!(!IsoWeek::new(2026, 51).unwrap().contains(date(2027, 1, 1)));
    }

    #[test]
    fn displays_correct_date() {
        assert_eq!(IsoWeek::new(2027, 1).unwrap().to_string(), "2027-W01");
        assert_eq!(IsoWeek::new(2027, 10).unwrap().to_string(), "2027-W10");
    }
}
