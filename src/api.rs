use crate::mcp::{McpRequest, McpServer};
use crate::profile::CognitiveProfile;
use crate::swarm::{MetacognitiveSwarm, SwarmTaskInput};
use axum::{
    extract::Json,
    routing::{get, post},
    Router,
};
use serde_json::{json, Value};
use std::sync::Arc;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(health_check, get_profile, run_swarm, handle_mcp_http),
    tags(
        (name = "bgustswarm", description = "Metacognitive Agent Swarm & MCP Server REST API")
    )
)]
pub struct ApiDoc;

pub fn app_router() -> Router {
    let mcp_server = Arc::new(McpServer::new());

    Router::new()
        .route("/health", get(health_check))
        .route("/profiles/default", get(get_profile))
        .route("/swarm/run", post(run_swarm))
        .route("/mcp", post(move |body| handle_mcp_http(body, mcp_server)))
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
}

#[utoipa::path(
    get,
    path = "/health",
    responses((status = 200, description = "Health status ok"))
)]
pub async fn health_check() -> Json<Value> {
    Json(json!({ "status": "UP", "service": "bgustswarm" }))
}

#[utoipa::path(
    get,
    path = "/profiles/default",
    responses((status = 200, description = "Get default August cognitive profile"))
)]
pub async fn get_profile() -> Json<Value> {
    let profile = CognitiveProfile::default_august_heuristics();
    Json(json!(profile))
}

#[utoipa::path(
    post,
    path = "/swarm/run",
    request_body = Value,
    responses((status = 200, description = "Run Metacognitive Swarm task execution"))
)]
pub async fn run_swarm(Json(payload): Json<Value>) -> Json<Value> {
    let task_id = payload.get("task_id").and_then(|v| v.as_str()).unwrap_or("task_001").to_string();
    let stmt = payload.get("problem_statement").and_then(|v| v.as_str()).unwrap_or("Default Metacognitive Task").to_string();

    let input = SwarmTaskInput {
        task_id,
        problem_statement: stmt,
    };

    let profile = CognitiveProfile::default_august_heuristics();
    let swarm = MetacognitiveSwarm::new(profile);

    match swarm.execute_task(&input) {
        Ok(result) => Json(json!({ "success": true, "result": result })),
        Err(e) => Json(json!({ "success": false, "error": e.to_string() })),
    }
}

#[utoipa::path(
    post,
    path = "/mcp",
    request_body = Value,
    responses((status = 200, description = "Handle MCP JSON-RPC call over HTTP"))
)]
pub async fn handle_mcp_http(
    Json(req_val): Json<Value>,
    mcp_server: Arc<McpServer>,
) -> Json<Value> {
    if let Ok(req) = serde_json::from_value::<McpRequest>(req_val) {
        let resp = mcp_server.handle_rpc(req);
        Json(json!(resp))
    } else {
        Json(json!({
            "jsonrpc": "2.0",
            "id": null,
            "error": { "code": -32600, "message": "Invalid Request" }
        }))
    }
}
