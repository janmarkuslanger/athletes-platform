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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_correct_weight() {
        let weight = Weight::from_grams(67);
        assert_eq!(weight.grams(), 67);
    }
}
