use crate::{
    discipline::{Discipline, DisciplineId, DisciplineName},
    error::TrainingError,
    repository::DisciplineRepository,
};

pub async fn list_disciplines(
    repo: &impl DisciplineRepository,
) -> Result<Vec<Discipline>, TrainingError> {
    let disciplines = repo.list().await?;
    Ok(disciplines)
}

pub async fn add_discipline(
    repo: &impl DisciplineRepository,
    discipline_id: DisciplineId,
    name: &str,
) -> Result<Discipline, TrainingError> {
    let name = DisciplineName::new(name)?;
    let disciplines = list_disciplines(repo).await?;

    for discipline in disciplines {
        if discipline.name().as_str().to_lowercase() == name.as_str().to_lowercase() {
            return Err(TrainingError::DuplicateDisciplineName(
                discipline.name().clone(),
            ));
        }
    }

    let discipline = Discipline::new(discipline_id, name);

    repo.save(&discipline).await?;
    Ok(discipline)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discipline::{DisciplineId, DisciplineNameError};
    use crate::repository::RepositoryError;
    use std::sync::Mutex;
    use uuid::Uuid;

    struct FakeRepository {
        disciplines: Mutex<Vec<Discipline>>,
    }

    impl FakeRepository {
        fn new() -> Self {
            Self {
                disciplines: Mutex::new(Vec::new()),
            }
        }
    }

    impl DisciplineRepository for FakeRepository {
        async fn list(&self) -> Result<Vec<Discipline>, RepositoryError> {
            let disciplines = self.disciplines.lock().unwrap();
            Ok(disciplines.clone())
        }
        async fn save(&self, discipline: &Discipline) -> Result<(), RepositoryError> {
            let mut disciplines = self.disciplines.lock().unwrap();
            disciplines.push(discipline.clone());
            Ok(())
        }
    }

    fn create_discipline(id: u128, name: &str) -> Discipline {
        let id = DisciplineId::new(Uuid::from_u128(id));
        let name = DisciplineName::new(name);
        Discipline::new(id, name.unwrap())
    }

    #[tokio::test]
    async fn list_disciplines_returns_saved_disciplines() {
        let repo = FakeRepository::new();
        let running = create_discipline(48, "Running");
        repo.save(&running).await.unwrap();

        let disciplines = list_disciplines(&repo).await.unwrap();
        assert_eq!(disciplines, vec![running.clone()]);

        let lifting = create_discipline(50, "Lifting");
        repo.save(&lifting).await.unwrap();
        let disciplines = list_disciplines(&repo).await.unwrap();
        assert_eq!(disciplines, vec![running, lifting]);
    }

    #[tokio::test]
    async fn add_correct_discipline() {
        let repo = FakeRepository::new();
        let id = DisciplineId::new(Uuid::from_u128(48));
        let discipline = add_discipline(&repo, id, "Weightlifting").await.unwrap();
        assert_eq!(discipline.id(), id);
        assert_eq!(discipline.name().as_str(), "Weightlifting");
        let disciplines = list_disciplines(&repo).await.unwrap();
        assert_eq!(disciplines.len(), 1);
    }

    #[tokio::test]
    async fn add_empty_discipline_shows_error() {
        let repo = FakeRepository::new();
        let id = DisciplineId::new(Uuid::from_u128(48));
        let result = add_discipline(&repo, id, "").await;
        assert_eq!(
            result,
            Err(TrainingError::InvalidDisciplineName(
                DisciplineNameError::Empty
            ))
        );
        let disciplines = list_disciplines(&repo).await.unwrap();
        assert_eq!(disciplines.len(), 0);
    }

    #[tokio::test]
    async fn add_exact_duplicated_discipline_shows_error() {
        let repo = FakeRepository::new();
        let id = DisciplineId::new(Uuid::from_u128(48));
        let result = add_discipline(&repo, id, "Cycling").await;
        let disciplines = list_disciplines(&repo).await.unwrap();
        assert!(&result.is_ok());
        assert_eq!(disciplines.len(), 1);

        let id = DisciplineId::new(Uuid::from_u128(40));
        let result = add_discipline(&repo, id, "Cycling").await;
        assert_eq!(
            result,
            Err(TrainingError::DuplicateDisciplineName(
                DisciplineName::new("Cycling").unwrap()
            ))
        );
    }

    #[tokio::test]
    async fn add_different_duplicated_discipline_shows_error() {
        let repo = FakeRepository::new();
        let id = DisciplineId::new(Uuid::from_u128(48));
        let result = add_discipline(&repo, id, "Running").await;
        let disciplines = list_disciplines(&repo).await.unwrap();
        assert!(&result.is_ok());
        assert_eq!(disciplines.len(), 1);

        let id = DisciplineId::new(Uuid::from_u128(40));
        let result = add_discipline(&repo, id, "        running ").await;
        assert_eq!(
            result,
            Err(TrainingError::DuplicateDisciplineName(
                DisciplineName::new("Running").unwrap()
            ))
        );
    }
}
