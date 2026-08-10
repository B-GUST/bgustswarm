use bgustswarm::mcp::{McpRequest, McpServer};
use serde_json::json;

#[test]
fn test_mcp_server_tools_list() {
    let server = McpServer::new();
    let req = McpRequest {
        jsonrpc: "2.0".to_string(),
        id: json!(1),
        method: "tools/list".to_string(),
        params: None,
    };

    let resp = server.handle_rpc(req);
    assert_eq!(resp.jsonrpc, "2.0");
    assert!(resp.result.is_some());
    let tools = resp.result.unwrap()["tools"].as_array().unwrap().clone();
    assert_eq!(tools.len(), 5);
}

#[test]
fn test_mcp_server_critic_call() {
    let server = McpServer::new();
    let req = McpRequest {
        jsonrpc: "2.0".to_string(),
        id: json!(2),
        method: "tools/call".to_string(),
        params: Some(json!({
            "name": "bgust_metacognition_critic_evaluate",
            "arguments": {
                "generated_output": "Clean implementation with zero silent try/catch blocks"
            }
        })),
    };

    let resp = server.handle_rpc(req);
    assert!(resp.result.is_some());
    let content = resp.result.unwrap()["content"][0]["text"].as_str().unwrap().to_string();
    assert!(content.contains("quality_score"));
}
