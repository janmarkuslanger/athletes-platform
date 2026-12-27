pub mod discipline;
pub mod exercise;
pub mod week;
pub use discipline::{add_discipline, list_disciplines};
pub use exercise::{add_exercise, list_exercises};
pub use week::{create_week, get_week, update_week_notes};
