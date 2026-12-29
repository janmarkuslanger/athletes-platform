use std::fmt;

use jiff::civil::Date;
use uuid::Uuid;

use crate::prescription::Meters;

#[derive(Debug, PartialEq)]
pub enum EventError {
    EmptyName,
}

impl fmt::Display for EventError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            EventError::EmptyName => write!(f, "event name is not allowed to be empty"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EventId(Uuid);

impl EventId {
    pub fn new(uuid: Uuid) -> Self {
        Self(uuid)
    }

    pub fn as_uuid(&self) -> Uuid {
        self.0
    }
}

impl fmt::Display for EventId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    id: EventId,
    name: String,
    date: Date,
    distance: Option<Meters>,
    goal: Option<String>,
    result: Option<String>,
}

impl Event {
    pub fn new(
        id: EventId,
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
            id,
            name,
            date,
            distance,
            goal,
            result,
        })
    }

    pub fn id(&self) -> EventId {
        self.id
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
        let event = Event::new(
            EventId::new(Uuid::from_u128(1)),
            "   ",
            Date::constant(2019, 10, 1),
            None,
            None,
            None,
        );
        assert_eq!(event, Err(EventError::EmptyName));
    }

    #[test]
    fn filled_name_works() {
        let mut event = Event::new(
            EventId::new(Uuid::from_u128(1)),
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
