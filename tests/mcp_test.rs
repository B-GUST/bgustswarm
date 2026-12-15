use bgustswarm::mcp::{McpRequest, McpResponse, McpServer};
use serde_json::{json, Value};

fn build_request(id: Option<Value>, method: &str, params: Option<Value>) -> McpRequest {
    McpRequest {
        jsonrpc: "2.0".to_string(),
        id,
        method: method.to_string(),
        params,
    }
}

/// Extracts and parses the JSON payload returned inside a `tools/call` result.
fn tool_payload(response: &McpResponse) -> Value {
    let result = response.result.as_ref().expect("tool call must return a result");
    let text = result["content"][0]["text"]
        .as_str()
        .expect("tool content must be text")
        .to_string();
    serde_json::from_str(&text).expect("tool payload must be valid JSON")
}

#[test]
fn test_mcp_initialize_reports_protocol_and_server_info() {
    let server = McpServer::new();
    let response = server.handle_rpc(build_request(Some(json!(1)), "initialize", None));

    assert_eq!(response.jsonrpc, "2.0");
    assert_eq!(response.id, Some(json!(1)));
    assert!(response.error.is_none());

    let result = response.result.expect("initialize must return a result");
    assert_eq!(result["protocolVersion"], "2024-11-05");
    assert_eq!(result["capabilities"]["tools"], json!({}));
    assert_eq!(result["serverInfo"]["name"], "bgustswarm");
    assert!(result["serverInfo"]["version"].is_string());
}

#[test]
fn test_mcp_tools_list_exposes_input_schema_for_every_tool() {
    let server = McpServer::new();
    let response = server.handle_rpc(build_request(Some(json!(2)), "tools/list", None));

    assert!(response.error.is_none());
    let tools = response.result.expect("tools/list must return a result")["tools"]
        .as_array()
        .expect("tools must be an array")
        .clone();

    assert_eq!(tools.len(), 5);
    for tool in tools {
        let name = tool["name"].as_str().expect("tool must expose a name");
        let schema = tool
            .get("inputSchema")
            .unwrap_or_else(|| panic!("tool {} must expose an inputSchema", name));
        assert_eq!(schema["type"], "object");
        assert!(schema["properties"].is_object());
    }
}

#[test]
fn test_mcp_shadow_calibrate_identical_texts_score_one() {
    let server = McpServer::new();
    let response = server.handle_rpc(build_request(
        Some(json!(3)),
        "tools/call",
        Some(json!({
            "name": "bgust_metacognition_shadow_calibrate",
            "arguments": {
                "generated_output": "Strict modular design with typed boundaries",
                "gold_standard": "Strict modular design with typed boundaries"
            }
        })),
    ));

    assert!(response.error.is_none());
    let payload = tool_payload(&response);
    assert_eq!(payload["similarity_score"], json!(1.0));
    assert!(
            payload.get("prompt_patch").is_none(),
            "no patch must be generated when the similarity already reaches the threshold"
    );
}

#[test]
fn test_mcp_shadow_calibrate_disjoint_texts_score_zero() {
    let server = McpServer::new();
    let response = server.handle_rpc(build_request(
        Some(json!(4)),
        "tools/call",
        Some(json!({
            "name": "bgust_metacognition_shadow_calibrate",
            "arguments": {
                "generated_output": "alpha beta gamma",
                "gold_standard": "delta epsilon zeta"
            }
        })),
    ));

    assert!(response.error.is_none());
    let payload = tool_payload(&response);
    assert_eq!(payload["similarity_score"], json!(0.0));
    assert!(
            payload.get("prompt_patch").is_some(),
            "a patch must be generated when the similarity is below the threshold"
    );
}

#[test]
fn test_mcp_shadow_calibrate_requires_both_fields() {
    let server = McpServer::new();
    let response = server.handle_rpc(build_request(
        Some(json!(5)),
        "tools/call",
        Some(json!({
            "name": "bgust_metacognition_shadow_calibrate",
            "arguments": {
                "generated_output": "only the generated output"
            }
        })),
    ));

    assert!(response.result.is_none());
    let error = response.error.expect("missing arguments must be reported");
    let message = error["message"].as_str().expect("error must carry a message");
    assert!(message.contains("gold_standard"));
}

#[test]
fn test_mcp_notifications_do_not_produce_a_response() {
    let server = McpServer::new();
    let response = server.handle_rpc(build_request(None, "notifications/initialized", None));

    assert!(
            response.id.is_none(),
            "a notification carries no id and must not be answered"
    );
    assert!(response.error.is_none());
    assert_eq!(response.result, Some(Value::Null));
}

#[test]
fn test_mcp_server_critic_call() {
    let server = McpServer::new();
    let response = server.handle_rpc(build_request(
        Some(json!(6)),
        "tools/call",
        Some(json!({
            "name": "bgust_metacognition_critic_evaluate",
            "arguments": {
                "generated_output": "Clean implementation with explicit error handling"
            }
        })),
    ));

    assert!(response.result.is_some());
    let content = response.result.unwrap()["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(content.contains("quality_score"));
}
