use std::sync::Arc;

use mcp::server::McpServer;
use rmcp::ServiceExt;
use storage::in_memory::InMemoryExerciseRepository;

#[tokio::test]
async fn server_offers_tools() {
    let (server_side, client_side) = tokio::io::duplex(4096);
    let server = McpServer::new(Arc::new(InMemoryExerciseRepository::default()));

    tokio::spawn(async move {
        let running = server.serve(server_side).await.unwrap();
        running.waiting().await.unwrap();
    });

    let client = ().serve(client_side).await.unwrap();

    let tools = client.list_all_tools().await.unwrap();
    let mut names = Vec::new();
    for tool in &tools {
        names.push(tool.name.to_string());
    }

    names.sort();
    assert_eq!(names, vec!["add_exercise", "list_exercises"]);

    client.cancel().await.unwrap();
}
