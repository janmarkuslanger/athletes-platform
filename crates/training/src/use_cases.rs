pub mod discipline;
pub mod exercise;
pub mod week;
pub use discipline::{add_discipline, list_disciplines};
pub use exercise::{add_exercise, list_exercises};
pub use week::{create_week, get_week, update_week_notes};
pub mod session;
pub mod session_exercise;
pub use session::{
    add_session, get_session, remove_session, set_session_status, update_session_note,
};
pub use session_exercise::{
    add_session_exercise, get_session_exercise, record_exercise_result, record_set,
    remove_session_exercise,
};
#[cfg(test)]
mod fakes;
