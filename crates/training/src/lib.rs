pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

pub mod math {
    pub fn multiply(left: u64, right: u64) -> u64 {
        left * right
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    #[test]
    fn check_multiply() {
        let result = math::multiply(3, 4);
        assert_eq!(result, 12);
    }
}
