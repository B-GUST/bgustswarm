use crate::mcp::{McpRequest, McpServer};
use crate::profile::CognitiveProfile;
use crate::swarm::{MetacognitiveSwarm, SwarmTaskInput};
use axum::{
    extract::{DefaultBodyLimit, Json},
    http::StatusCode,
    routing::{get, post},
    Router,
};
use serde_json::{json, Value};
use std::sync::Arc;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

/// Maximum accepted request body size (2 MiB).
pub const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;

#[derive(OpenApi)]
#[openapi(
    paths(health_check, get_profile, evaluate_swarm, handle_mcp_http),
    tags(
        (name = "bgustswarm", description = "Metacognitive Agent Swarm & MCP Server REST API")
    )
)]
pub struct ApiDoc;

pub fn app_router() -> Router {
    let mcp_server = Arc::new(McpServer::new());

    // Protected surface: every route below requires a valid service token.
    let protected = Router::new()
        .route("/profiles/default", get(get_profile))
        .route("/swarm/run", post(evaluate_swarm))
        .route("/v1/swarm/evaluate", post(evaluate_swarm))
        .route("/mcp", post(move |body| handle_mcp_http(body, mcp_server)))
        .route_layer(axum::middleware::from_fn(
            bgust_common::auth::auth_middleware,
        ));

    Router::new()
        // Public surface: liveness, OpenAPI document and Swagger UI.
        .route("/health", get(health_check))
        .merge(
            SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()),
        )
        .merge(protected)
        .layer(bgust_common::config::cors_layer())
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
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

/// Runs the metacognitive swarm against the real inference backend.
///
/// `POST /v1/swarm/evaluate` (and its backwards compatible alias `POST /swarm/run`)
/// answers `200` with the evaluation payload only when the backend really produced an
/// answer, and `502 Bad Gateway` otherwise.
#[utoipa::path(
    post,
    path = "/v1/swarm/evaluate",
    request_body = Value,
    responses(
        (status = 200, description = "Metacognitive swarm evaluation completed"),
        (status = 502, description = "The inference backend (bgustinfer) could not be reached or failed")
    )
)]
pub async fn evaluate_swarm(Json(payload): Json<Value>) -> (StatusCode, Json<Value>) {
    let task_id = payload
        .get("task_id")
        .and_then(|value| value.as_str())
        .unwrap_or("task_001")
        .to_string();
    let problem_statement = payload
        .get("problem_statement")
        .or_else(|| payload.get("prompt"))
        .and_then(|value| value.as_str())
        .unwrap_or("Default Metacognitive Task")
        .to_string();

    let input = SwarmTaskInput {
        task_id: task_id.clone(),
        problem_statement,
    };

    let profile = CognitiveProfile::default_august_heuristics();
    let swarm = MetacognitiveSwarm::new(profile);

    match swarm.execute_task(&input).await {
        Ok(result) => (
            StatusCode::OK,
            Json(json!({
                "task_id": result.task_id,
                "final_score": result.critic_evaluation.quality_score,
                "critic_iterations": result.iterations,
                "passed": result.critic_evaluation.passed,
                "output": result.final_output,
                "trace": result.trace,
            })),
        ),
        Err(error) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({
                "task_id": task_id,
                "error": "inference_backend_failure",
                "message": error.to_string(),
            })),
        ),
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
