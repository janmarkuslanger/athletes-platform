use sqlx::SqlitePool;
use training::{
    discipline::{Discipline, DisciplineId, DisciplineName},
    repository::{DisciplineRepository, RepositoryError},
};
use uuid::Uuid;

pub struct SqliteDisciplineRepository {
    pool: SqlitePool,
}

impl SqliteDisciplineRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

impl DisciplineRepository for SqliteDisciplineRepository {
    async fn list(&self) -> Result<Vec<Discipline>, RepositoryError> {
        let rows = sqlx::query!("SELECT id, name FROM disciplines ORDER BY id")
            .fetch_all(&self.pool)
            .await
            .map_err(|error| RepositoryError::new(&error.to_string()))?;

        let mut disciplines = Vec::new();

        for row in &rows {
            let uuid = Uuid::parse_str(&row.id).map_err(|error| {
                RepositoryError::new(&format!("invalid id in database: {error}"))
            })?;

            let id = DisciplineId::new(uuid);
            let name = DisciplineName::new(&row.name).map_err(|error| {
                RepositoryError::new(&format!("invalid name in database: {error}"))
            })?;
            let discipline = Discipline::new(id, name);
            disciplines.push(discipline);
        }

        Ok(disciplines)
    }
    async fn save(&self, discipline: &Discipline) -> Result<(), RepositoryError> {
        let id = discipline.id().to_string();
        let name = discipline.name().as_str();
        sqlx::query!("INSERT INTO disciplines (id, name) VALUES(?, ?)", id, name)
            .execute(&self.pool)
            .await
            .map_err(|error| RepositoryError::new(&error.to_string()))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sqlite::connect;

    fn create_id(id: u128) -> DisciplineId {
        DisciplineId::new(Uuid::from_u128(id))
    }

    fn create_discipline(id: u128, name: &str) -> Discipline {
        Discipline::new(create_id(id), DisciplineName::new(name).unwrap())
    }

    #[tokio::test]
    async fn create_and_list_disciplines() {
        let weightlifting = create_discipline(1, "Olympic weightlifting");
        let tt = create_discipline(2, "Tabletennis");

        let pool = connect(":memory:").await.unwrap();
        let repo = SqliteDisciplineRepository::new(pool);

        repo.save(&weightlifting).await.unwrap();
        repo.save(&tt).await.unwrap();

        let disciplines = repo.list().await.unwrap();
        assert_eq!(disciplines, vec![weightlifting, tt]);
    }

    #[tokio::test]
    async fn rejects_duplicate_name_ignoring_case() {
        let first = create_discipline(1, "Running");
        let second = create_discipline(2, "running");

        let pool = connect(":memory:").await.unwrap();
        let repo = SqliteDisciplineRepository::new(pool);

        repo.save(&first).await.unwrap();
        let result = repo.save(&second).await;
        assert!(result.is_err());
    }
}
