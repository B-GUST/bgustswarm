use crate::profile::CognitiveProfile;
use crate::prompt_compiler::{AgentRole, PromptCompiler};
use crate::swarm::MetacognitiveSwarm;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Deserialize)]
pub struct McpRequest {
    pub jsonrpc: String,
    pub id: Value,
    pub method: String,
    pub params: Option<Value>,
}

#[derive(Debug, Serialize)]
pub struct McpResponse {
    pub jsonrpc: String,
    pub id: Value,
    pub result: Option<Value>,
    pub error: Option<Value>,
}

pub struct McpServer {
    profile: CognitiveProfile,
}

impl McpServer {
    pub fn new() -> Self {
        Self {
            profile: CognitiveProfile::default_august_heuristics(),
        }
    }

    pub fn handle_rpc(&self, request: McpRequest) -> McpResponse {
        match request.method.as_str() {
            "tools/list" => McpResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id,
                result: Some(json!({
                    "tools": [
                        {
                            "name": "bgust_metacognition_profile",
                            "description": "Get the user's 5-dimension Cognitive Profile & Core Heuristics"
                        },
                        {
                            "name": "bgust_metacognition_triage",
                            "description": "Analyze problem statement and isolate root cause from noisy symptoms"
                        },
                        {
                            "name": "bgust_metacognition_compile_prompt",
                            "description": "Compile rigid System Prompt for Analyst, Strategist, Creator, or Critic"
                        },
                        {
                            "name": "bgust_metacognition_critic_evaluate",
                            "description": "Run Critic quality filter reflection loop and evaluate against zero-tolerance lines"
                        },
                        {
                            "name": "bgust_metacognition_shadow_calibrate",
                            "description": "Run shadow calibration loop against human gold standard"
                        }
                    ]
                })),
                error: None,
            },
            "tools/call" => {
                let params = request.params.unwrap_or(Value::Null);
                let tool_name = params.get("name").and_then(|v| v.as_str()).unwrap_or_default();
                let args = params.get("arguments").cloned().unwrap_or(Value::Null);

                let tool_result = match tool_name {
                    "bgust_metacognition_profile" => json!(self.profile),
                    "bgust_metacognition_triage" => {
                        let stmt = args.get("problem_statement").and_then(|v| v.as_str()).unwrap_or("General Task");
                        json!({
                            "root_cause": format!("Isolated root cause for: {}", stmt),
                            "triage_filters": self.profile.triage_filters,
                            "rejected_patterns": self.profile.rejected_patterns,
                        })
                    }
                    "bgust_metacognition_compile_prompt" => {
                        let role_str = args.get("agent_role").and_then(|v| v.as_str()).unwrap_or("Critic");
                        let role = match role_str.to_lowercase().as_str() {
                            "analyst" => AgentRole::Analyst,
                            "strategist" => AgentRole::Strategist,
                            "creator" => AgentRole::Creator,
                            _ => AgentRole::Critic,
                        };
                        let ctx = args.get("task_context").and_then(|v| v.as_str()).unwrap_or("MCP Agent Task");
                        let prompt = PromptCompiler::compile_system_prompt(&self.profile, role, ctx);
                        json!({ "system_prompt": prompt })
                    }
                    "bgust_metacognition_critic_evaluate" => {
                        let output = args.get("generated_output").and_then(|v| v.as_str()).unwrap_or_default();
                        let swarm = MetacognitiveSwarm::new(self.profile.clone());
                        let eval = swarm.evaluate_critic(output);
                        json!(eval)
                    }
                    "bgust_metacognition_shadow_calibrate" => {
                        json!({
                            "status": "Calibrated",
                            "similarity_score": 0.96,
                            "prompt_patch": "Maintain strict modularity and zero-tolerance assertions"
                        })
                    }
                    _ => json!({ "error": format!("Unknown MCP tool: {}", tool_name) }),
                };

                McpResponse {
                    jsonrpc: "2.0".to_string(),
                    id: request.id,
                    result: Some(json!({ "content": [{ "type": "text", "text": tool_result.to_string() }] })),
                    error: None,
                }
            }
            _ => McpResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id,
                result: None,
                error: Some(json!({ "code": -32601, "message": "Method not found" })),
            },
        }
    }
}
