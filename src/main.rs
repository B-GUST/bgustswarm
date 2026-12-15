use anyhow::Result;
use bgust_common::registry::{bind_available, RegistryStore, ServiceRegistration};
use bgustswarm::api::app_router;
use bgustswarm::mcp::{McpRequest, McpServer};
use std::io::{self, BufRead};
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
                if l.trim().is_empty() {
                    continue;
                }
                if let Ok(req) = serde_json::from_str::<McpRequest>(&l) {
                    let resp = server.handle_rpc(req);
                    // JSON-RPC 2.0: notifications (no `id`) MUST NOT produce a response.
                    if resp.id.is_some() {
                        println!("{}", serde_json::to_string(&resp)?);
                    }
                }
            }
        }
        return Ok(());
    }

    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let app = app_router();

    let host = bgust_common::config::env_or("BGUST_SWARM_HOST", "127.0.0.1");
    let preferred_port: u16 = bgust_common::config::port_or(
        "BGUST_SWARM_PORT",
        bgust_common::config::DEFAULT_SWARM_PORT,
    );
    let port = bind_available(preferred_port, 20);
    let bind_target = format!("{}:{}", host, port);
    let listener = tokio::net::TcpListener::bind(bind_target.as_str()).await?;
    let bound_addr = listener.local_addr()?;

    info!(
        "🤖 bgustswarm listening on http://{} (preferred: {})",
        bound_addr, preferred_port
    );
    info!("   Swagger UI: http://{}:{}/docs", host, port);
    info!("   MCP Endpoint: http://{}:{}/mcp", host, port);

    let registration = ServiceRegistration {
        name: "bgustswarm".to_string(),
        base_url: format!("http://{}:{}", host, port),
        health_path: "/health".to_string(),
        openapi_path: "/api-docs/openapi.json".to_string(),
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
