use anyhow::Result;
use bgust_common::registry::{bind_available, RegistryStore, ServiceRegistration};
use bgustswarm::api::app_router;
use bgustswarm::mcp::{McpRequest, McpServer};
use std::io::{self, BufRead};
use std::net::SocketAddr;
use tracing::info;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 && args[1] == "--mcp-stdio" {
        // Run as Stdio MCP Server for aiyoucli or Claude Desktop
        let server = McpServer::new();
        let stdin = io::stdin();
        for line in stdin.lock().lines() {
            if let Ok(l) = line {
                if let Ok(req) = serde_json::from_str::<McpRequest>(&l) {
                    let resp = server.handle_rpc(req);
                    println!("{}", serde_json::to_string(&resp)?);
                }
            }
        }
        return Ok(());
    }

    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let app = app_router();
    let preferred_port: u16 = 5006;
    let port = bind_available(preferred_port, 20);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    info!(
        "🤖 bgustswarm listening on http://{} (preferred: {})",
        addr, preferred_port
    );
    info!("   Swagger UI: http://127.0.0.1:{}/docs", port);
    info!("   MCP Endpoint: http://127.0.0.1:{}/mcp", port);

    let registration = ServiceRegistration {
        name: "bgustswarm".to_string(),
        base_url: format!("http://127.0.0.1:{}", port),
        health_path: "/health".to_string(),
        openapi_path: "/docs".to_string(),
        description: "Metacognitive Agent Swarm & MCP Server microservice".to_string(),
        tags: vec!["swarm".to_string(), "mcp".to_string(), "metacognition".to_string()],
        pid: Some(std::process::id()),
        started_at: chrono::Utc::now().to_rfc3339(),
    };
    let reg_store = RegistryStore::default();
    let _ = reg_store.register(registration);

    axum::serve(listener, app).await?;
    Ok(())
}
