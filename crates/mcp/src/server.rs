use std::sync::Arc;

use crate::dto::{AddExerciseRequest, ExerciseResponse};
use rmcp::{
    Json, ServerHandler,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    tool, tool_handler, tool_router,
};
use rmcp::{ServiceExt, transport::stdio};
use std::error::Error;
use training::exercise::ExerciseId;
use training::repository::ExerciseRepository;
use uuid::Uuid;

pub struct McpServer<R: ExerciseRepository + Send + Sync + 'static> {
    repository: Arc<R>,
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl<R: ExerciseRepository + Send + Sync + 'static> McpServer<R> {
    pub fn new(repository: Arc<R>) -> Self {
        Self {
            repository,
            tool_router: Self::tool_router(),
        }
    }

    /// List all exercises in the athlete's exercise pool.
    #[tool]
    pub async fn list_exercises(&self) -> Result<Json<Vec<ExerciseResponse>>, String> {
        let exercises = training::use_cases::list_exercises(&*self.repository)
            .await
            .map_err(|error| error.to_string())?;

        let mut response = Vec::new();
        for exercise in &exercises {
            response.push(ExerciseResponse::from(exercise));
        }

        Ok(Json(response))
    }

    /// Add an exercise to the pool.
    #[tool]
    pub async fn add_exercise(
        &self,
        Parameters(request): Parameters<AddExerciseRequest>,
    ) -> Result<Json<ExerciseResponse>, String> {
        let name = request.name;
        let id = ExerciseId::new(Uuid::now_v7());
        let exercise = training::use_cases::add_exercise(&*self.repository, id, &name)
            .await
            .map_err(|error| error.to_string())?;
        Ok(Json(ExerciseResponse::from(&exercise)))
    }
}

#[tool_handler(router = self.tool_router)]
impl<R: ExerciseRepository + Send + Sync + 'static> ServerHandler for McpServer<R> {}

impl<R: ExerciseRepository + Send + Sync + 'static> McpServer<R> {
    pub async fn serve_stdio(self) -> Result<(), Box<dyn Error>> {
        let running = self.serve(stdio()).await?;
        running.waiting().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use storage::in_memory::InMemoryExerciseRepository;
    use training::exercise::{Exercise, ExerciseId, ExerciseName};
    use uuid::Uuid;

    use super::*;

    #[tokio::test]
    async fn server_response_is_valid() {
        let repo = InMemoryExerciseRepository::default();
        let uuid = Uuid::from_u128(48);
        let exercise = Exercise::new(ExerciseId::new(uuid), ExerciseName::new("Squat").unwrap());
        repo.save(&exercise).await.unwrap();

        let server = McpServer::new(Arc::new(repo));
        let response = server.list_exercises().await.unwrap().0;
        assert_eq!(
            response,
            vec![ExerciseResponse {
                id: uuid.to_string(),
                name: String::from("Squat")
            }]
        );
    }

    #[tokio::test]
    async fn adding_one_exercise() {
        let repo = InMemoryExerciseRepository::default();
        let server = McpServer::new(Arc::new(repo));

        let request = AddExerciseRequest {
            name: "Squat".to_string(),
        };
        let response = server.add_exercise(Parameters(request)).await.unwrap().0;
        assert_eq!(response.name, "Squat");

        let exercises = server.list_exercises().await.unwrap().0;
        assert_eq!(exercises, vec![response]);
    }

    #[tokio::test]
    async fn adding_two_exercises_fails() {
        let repo = InMemoryExerciseRepository::default();
        let server = McpServer::new(Arc::new(repo));

        server
            .add_exercise(Parameters(AddExerciseRequest {
                name: "Squat".to_string(),
            }))
            .await
            .unwrap();

        let error = server
            .add_exercise(Parameters(AddExerciseRequest {
                name: "Squat".to_string(),
            }))
            .await
            .err()
            .unwrap();

        assert_eq!(error, "exercise already exists: Squat");
    }
}
