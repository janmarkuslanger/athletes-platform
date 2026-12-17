use mcp::server::McpServer;
use std::sync::Arc;
use storage::sqlite::SqliteExerciseRepository;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = std::env::var("ATHLETES_DATABASE_PATH").unwrap_or_else(|_| "athletes.db".to_string());

    let pool = storage::sqlite::connect(&db).await?;
    let repo = Arc::new(SqliteExerciseRepository::new(pool));

    let server = McpServer::new(repo);
    server.serve_stdio().await
}
