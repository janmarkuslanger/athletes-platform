use std::fmt;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DisciplineId(Uuid);

impl DisciplineId {
    pub fn new(uuid: Uuid) -> Self {
        Self(uuid)
    }

    pub fn as_uuid(&self) -> Uuid {
        self.0
    }
}

impl fmt::Display for DisciplineId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl fmt::Display for DisciplineName {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, PartialEq)]
pub enum DisciplineNameError {
    Empty,
    TooLong,
}

impl fmt::Display for DisciplineNameError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DisciplineNameError::Empty => write!(f, "discipline name is not allowed to be empty"),
            DisciplineNameError::TooLong => write!(
                f,
                "discipline name must be at most {} characters",
                DisciplineName::MAX_LENGTH
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DisciplineName(String);

impl DisciplineName {
    pub const MAX_LENGTH: usize = 100;

    pub fn new(name: &str) -> Result<Self, DisciplineNameError> {
        let name = String::from(name.trim());

        if name.is_empty() {
            return Err(DisciplineNameError::Empty);
        }

        if name.chars().count() > DisciplineName::MAX_LENGTH {
            return Err(DisciplineNameError::TooLong);
        }

        Ok(Self(name))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Discipline {
    id: DisciplineId,
    name: DisciplineName,
}

impl Discipline {
    pub fn new(id: DisciplineId, name: DisciplineName) -> Self {
        Self { id, name }
    }

    pub fn id(&self) -> DisciplineId {
        self.id
    }

    pub fn name(&self) -> &DisciplineName {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discipline_getter_return_values() {
        let uuid = Uuid::from_u128(48);
        let id = DisciplineId::new(uuid);
        let name = DisciplineName::new(&"Ä".repeat(DisciplineName::MAX_LENGTH)).unwrap();

        let discipline = Discipline::new(id, name);
        assert_eq!(discipline.id().as_uuid(), uuid);
        assert_eq!(
            discipline.name().as_str(),
            &"Ä".repeat(DisciplineName::MAX_LENGTH)
        );
    }

    #[test]
    fn discipline_name_gets_trimmed() {
        let name = DisciplineName::new("       Olympic weightlifting   ").unwrap();

        assert_eq!(name.as_str(), "Olympic weightlifting");
    }

    #[test]
    fn discipline_name_too_long_fails() {
        let name = DisciplineName::new(&"Ä".repeat(DisciplineName::MAX_LENGTH + 1));

        assert_eq!(name, Err(DisciplineNameError::TooLong));
    }

    #[test]
    fn discipline_name_empty_fails() {
        let name = DisciplineName::new("  ");

        assert_eq!(name, Err(DisciplineNameError::Empty));
    }
}
