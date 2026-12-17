use mcp::server::McpServer;
use std::sync::Arc;
use storage::in_memory::InMemoryExerciseRepository;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let repo = Arc::new(InMemoryExerciseRepository::default());
    let server = McpServer::new(repo);
    server.serve_stdio().await
}
