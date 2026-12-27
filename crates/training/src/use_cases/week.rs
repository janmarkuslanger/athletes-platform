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

pub async fn update_week_notes(
    repo: &impl WeekRepository,
    week: IsoWeek,
    notes: Option<&str>,
) -> Result<(), TrainingError> {
    get_week(repo, week).await?;
    repo.update_week_notes(week, notes).await?;
    Ok(())
}

#[cfg(test)]
mod tests {

    use crate::use_cases::fakes::FakeWeekRepository;

    use super::*;

    #[tokio::test]
    async fn create_week_saves_once_and_rejects_duplicate() {
        let repo = FakeWeekRepository::new();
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

    #[tokio::test]
    async fn add_notes() {
        let repo = FakeWeekRepository::new();
        let iso_week = IsoWeek::new(2028, 1).unwrap();
        let training_week = TrainingWeek::new(iso_week, None);
        repo.save_week(&training_week).await.unwrap();
        let training_week = get_week(&repo, iso_week).await.unwrap();
        assert!(training_week.notes().is_none());
        update_week_notes(&repo, iso_week, Some("Hello world!"))
            .await
            .unwrap();
        let training_week = get_week(&repo, iso_week).await.unwrap();
        assert_eq!(training_week.notes(), Some("Hello world!"));

        let iso_week = IsoWeek::new(2028, 10).unwrap();
        let result = update_week_notes(&repo, iso_week, Some("Hello world!")).await;
        assert_eq!(result, Err(TrainingError::WeekNotFound(iso_week)));
    }
}
