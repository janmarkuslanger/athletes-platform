use crate::{
    error::TrainingError, repository::WeekRepository, training_week::TrainingWeek, week::IsoWeek,
};

pub async fn create_week(
    repo: &impl WeekRepository,
    week: IsoWeek,
    notes: Option<String>,
) -> Result<TrainingWeek, TrainingError> {
    let existing_week = repo.find_week(week).await?;

    if existing_week.is_some() {
        return Err(TrainingError::WeekAlreadyExists(week));
    }

    let training_week = TrainingWeek::new(week, notes);
    repo.save_week(&training_week).await?;
    Ok(training_week)
}

pub async fn get_week(
    repo: &impl WeekRepository,
    week: IsoWeek,
) -> Result<TrainingWeek, TrainingError> {
    let found_week = repo.find_week(week).await?;
    found_week.ok_or(TrainingError::WeekNotFound(week))
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::repository::RepositoryError;

    struct FakeRepository {
        weeks: Mutex<Vec<TrainingWeek>>,
    }

    impl FakeRepository {
        pub fn new() -> Self {
            Self {
                weeks: Mutex::new(Vec::new()),
            }
        }
    }

    impl WeekRepository for FakeRepository {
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
            _week: IsoWeek,
            _note: Option<&str>,
        ) -> Result<(), RepositoryError> {
            todo!();
        }
    }

    #[tokio::test]
    async fn create_week_saves_once_and_rejects_duplicate() {
        let repo = FakeRepository::new();
        let iso_week = IsoWeek::new(2028, 1).unwrap();

        let result = create_week(&repo, iso_week, None).await;
        assert!(result.is_ok());

        let found_training_week = get_week(&repo, iso_week).await.unwrap();
        assert_eq!(found_training_week.week().week(), 1);
        assert_eq!(found_training_week.week().year(), 2028);

        let result = create_week(&repo, iso_week, None).await;
        assert_eq!(result, Err(TrainingError::WeekAlreadyExists(iso_week)));

        let iso_week = IsoWeek::new(2028, 2).unwrap();
        let not_found = get_week(&repo, iso_week).await;
        assert_eq!(not_found, Err(TrainingError::WeekNotFound(iso_week)));
    }
}
