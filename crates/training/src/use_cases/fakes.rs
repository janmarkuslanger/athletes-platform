use crate::event::{Event, EventId};
use crate::exercise::{Exercise, ExerciseId};
use crate::max_entry::MaxEntry;
use crate::repository::{
    EventRepository, ExerciseRepository, MaxRepository, RepositoryError, SessionRepository,
    WeekRepository,
};
use crate::session::{Session, SessionExercise};
use crate::training_week::TrainingWeek;
use crate::week::IsoWeek;
use std::sync::Mutex;

pub struct FakeWeekRepository {
    weeks: Mutex<Vec<TrainingWeek>>,
}

impl FakeWeekRepository {
    pub fn new() -> Self {
        Self {
            weeks: Mutex::new(Vec::new()),
        }
    }
}

impl WeekRepository for FakeWeekRepository {
    async fn find_week(&self, week: IsoWeek) -> Result<Option<TrainingWeek>, RepositoryError> {
        let weeks = self.weeks.lock().unwrap();
        for training_week in weeks.iter() {
            if training_week.week() == week {
                return Ok(Some(training_week.clone()));
            }
        }

        Ok(None)
    }

    async fn save_week(&self, week: &TrainingWeek) -> Result<(), RepositoryError> {
        let mut weeks = self.weeks.lock().unwrap();
        weeks.push(week.clone());
        Ok(())
    }

    async fn update_week_notes(
        &self,
        week: IsoWeek,
        note: Option<&str>,
    ) -> Result<(), RepositoryError> {
        let final_note = note.map(|note| note.to_string());

        for training_week in self.weeks.lock().unwrap().iter_mut() {
            if training_week.week() == week {
                training_week.update_notes(final_note);
                return Ok(());
            }
        }
        Ok(())
    }
}

pub struct FakeSessionRepository {
    sessions: Mutex<Vec<Session>>,
    exercises: Mutex<Vec<SessionExercise>>,
}

impl FakeSessionRepository {
    pub fn new() -> Self {
        Self {
            sessions: Mutex::new(Vec::new()),
            exercises: Mutex::new(Vec::new()),
        }
    }
}

impl SessionRepository for FakeSessionRepository {
    async fn add_session(&self, _week: IsoWeek, session: &Session) -> Result<(), RepositoryError> {
        self.sessions.lock().unwrap().push(session.clone());
        Ok(())
    }
    async fn find_session(
        &self,
        id: crate::session::SessionId,
    ) -> Result<Option<Session>, RepositoryError> {
        for session in self.sessions.lock().unwrap().iter() {
            if session.id() == id {
                return Ok(Some(session.clone()));
            }
        }
        Ok(None)
    }
    async fn add_exercise(
        &self,
        _id: crate::session::SessionId,
        exercise: &crate::session::SessionExercise,
    ) -> Result<(), RepositoryError> {
        self.exercises.lock().unwrap().push(exercise.clone());
        Ok(())
    }
    async fn find_exercise(
        &self,
        exercise_id: crate::session::SessionExerciseId,
    ) -> Result<Option<crate::session::SessionExercise>, RepositoryError> {
        for exercise in self.exercises.lock().unwrap().iter() {
            if exercise.id() == exercise_id {
                return Ok(Some(exercise.clone()));
            }
        }
        Ok(None)
    }
    async fn remove_exercise(
        &self,
        exercise_id: crate::session::SessionExerciseId,
    ) -> Result<(), RepositoryError> {
        self.exercises
            .lock()
            .unwrap()
            .retain(|exercise| exercise.id() != exercise_id);
        Ok(())
    }
    async fn remove_session(&self, id: crate::session::SessionId) -> Result<(), RepositoryError> {
        self.sessions
            .lock()
            .unwrap()
            .retain(|session| session.id() != id);
        Ok(())
    }
    async fn update_exercise(
        &self,
        new_exercise: &crate::session::SessionExercise,
    ) -> Result<(), RepositoryError> {
        for exercise in self.exercises.lock().unwrap().iter_mut() {
            if exercise.id() == new_exercise.id() {
                *exercise = new_exercise.clone();
                return Ok(());
            }
        }

        Ok(())
    }
    async fn update_session(&self, update_session: &Session) -> Result<(), RepositoryError> {
        for session in self.sessions.lock().unwrap().iter_mut() {
            if session.id() == update_session.id() {
                *session = update_session.clone();
                return Ok(());
            }
        }
        Ok(())
    }
}

pub struct FakeExerciseRepository {
    exercises: Mutex<Vec<Exercise>>,
}

impl FakeExerciseRepository {
    pub fn new() -> Self {
        Self {
            exercises: Mutex::new(Vec::new()),
        }
    }
}

impl ExerciseRepository for FakeExerciseRepository {
    async fn list(&self) -> Result<Vec<Exercise>, RepositoryError> {
        let exercises = self.exercises.lock().unwrap();
        Ok(exercises.clone())
    }
    async fn save(&self, exercise: &Exercise) -> Result<(), RepositoryError> {
        let mut exercises = self.exercises.lock().unwrap();
        exercises.push(exercise.clone());
        Ok(())
    }
}

pub struct FakeMaxRepository {
    entries: Mutex<Vec<MaxEntry>>,
}

impl FakeMaxRepository {
    pub fn new() -> Self {
        Self {
            entries: Mutex::new(Vec::new()),
        }
    }
}

impl MaxRepository for FakeMaxRepository {
    async fn record(&self, entry: &MaxEntry) -> Result<(), RepositoryError> {
        self.entries.lock().unwrap().push(entry.clone());
        Ok(())
    }

    async fn list(&self) -> Result<Vec<MaxEntry>, RepositoryError> {
        todo!()
    }

    async fn history(&self, exercise_id: ExerciseId) -> Result<Vec<MaxEntry>, RepositoryError> {
        let mut history = Vec::new();
        for entry in self.entries.lock().unwrap().iter() {
            if entry.exercise_id() == exercise_id {
                history.push(entry.clone());
            }
        }
        Ok(history)
    }
}

pub struct FakeEventRepository {
    events: Mutex<Vec<Event>>,
}

impl FakeEventRepository {
    pub fn new() -> Self {
        Self {
            events: Mutex::new(Vec::new()),
        }
    }
}

impl EventRepository for FakeEventRepository {
    async fn list(&self) -> Result<Vec<Event>, RepositoryError> {
        Ok(self.events.lock().unwrap().clone())
    }

    async fn find(&self, id: EventId) -> Result<Option<Event>, RepositoryError> {
        for event in self.events.lock().unwrap().iter() {
            if event.id() == id {
                return Ok(Some(event.clone()));
            }
        }
        Ok(None)
    }

    async fn save(&self, event: &Event) -> Result<(), RepositoryError> {
        self.events.lock().unwrap().push(event.clone());
        Ok(())
    }

    async fn update(&self, new_event: &Event) -> Result<(), RepositoryError> {
        for event in self.events.lock().unwrap().iter_mut() {
            if event.id() == new_event.id() {
                *event = new_event.clone();
                return Ok(());
            }
        }
        Ok(())
    }
}
