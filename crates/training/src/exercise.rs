pub struct ExerciseName(pub String);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_exercise_name_correctness() {
        let exercise_name = ExerciseName(String::from("Deadlift"));
        assert_eq!(exercise_name.0, String::from("Deadlift"));
    }
}
