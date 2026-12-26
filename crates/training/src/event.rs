use jiff::civil::Date;

use crate::prescription::Meters;

#[derive(Debug, PartialEq)]
pub enum EventError {
    EmptyName,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    name: String,
    date: Date,
    distance: Option<Meters>,
    goal: Option<String>,
    result: Option<String>,
}

impl Event {
    pub fn new(
        name: &str,
        date: Date,
        distance: Option<Meters>,
        goal: Option<String>,
        result: Option<String>,
    ) -> Result<Self, EventError> {
        let name = String::from(name.trim());

        if name.is_empty() {
            return Err(EventError::EmptyName);
        }

        Ok(Self {
            name,
            date,
            distance,
            goal,
            result,
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn date(&self) -> Date {
        self.date
    }

    pub fn distance(&self) -> Option<Meters> {
        self.distance
    }

    pub fn goal(&self) -> Option<&str> {
        self.goal.as_deref()
    }

    pub fn result(&self) -> Option<&str> {
        self.result.as_deref()
    }

    pub fn record_result(&mut self, result: &str) {
        self.result = Some(result.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_name_fails() {
        let event = Event::new("   ", Date::constant(2019, 10, 1), None, None, None);
        assert_eq!(event, Err(EventError::EmptyName));
    }

    #[test]
    fn filled_name_works() {
        let mut event = Event::new(
            "  Cologne Marathon ",
            Date::constant(2019, 10, 1),
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(event.name(), "Cologne Marathon");
        assert!(event.result().is_none());

        event.record_result("2h");

        assert_eq!(event.result(), Some("2h"));
    }
}
