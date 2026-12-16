use std::sync::Arc;

use crate::dto::ExerciseResponse;
use rmcp::{
    Json, ServerHandler, handler::server::router::tool::ToolRouter, tool, tool_handler, tool_router,
};
use training::repository::ExerciseRepository;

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
}

#[tool_handler(router = self.tool_router)]
impl<R: ExerciseRepository + Send + Sync + 'static> ServerHandler for McpServer<R> {}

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
}
