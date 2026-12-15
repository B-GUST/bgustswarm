use crate::profile::CognitiveProfile;
use crate::prompt_compiler::{AgentRole, PromptCompiler};
use crate::swarm::{jaccard_similarity, MetacognitiveSwarm};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// MCP protocol revision implemented by this server.
pub const MCP_PROTOCOL_VERSION: &str = "2024-11-05";

#[derive(Debug, Deserialize)]
pub struct McpRequest {
    pub jsonrpc: String,
    /// JSON-RPC 2.0 notifications carry no `id`.
    #[serde(default)]
    pub id: Option<Value>,
    pub method: String,
    #[serde(default)]
    pub params: Option<Value>,
}

#[derive(Debug, Serialize)]
pub struct McpResponse {
    pub jsonrpc: String,
    pub id: Option<Value>,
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

    /// JSON Schema describing the arguments accepted by every exposed tool.
    fn tool_schemas() -> Value {
        json!({
            "bgust_metacognition_profile": {
                "type": "object",
                "properties": {},
                "required": []
            },
            "bgust_metacognition_triage": {
                "type": "object",
                "properties": {
                    "problem_statement": {
                        "type": "string",
                        "description": "Raw problem statement to triage and isolate the root cause from."
                    }
                },
                "required": ["problem_statement"]
            },
            "bgust_metacognition_compile_prompt": {
                "type": "object",
                "properties": {
                    "agent_role": {
                        "type": "string",
                        "description": "Target persona for the compiled system prompt.",
                        "enum": ["Analyst", "Strategist", "Creator", "Critic"]
                    },
                    "task_context": {
                        "type": "string",
                        "description": "Context injected as the task section of the system prompt."
                    }
                },
                "required": ["agent_role", "task_context"]
            },
            "bgust_metacognition_critic_evaluate": {
                "type": "object",
                "properties": {
                    "generated_output": {
                        "type": "string",
                        "description": "Candidate answer evaluated against the zero-tolerance lines."
                    }
                },
                "required": ["generated_output"]
            },
            "bgust_metacognition_shadow_calibrate": {
                "type": "object",
                "properties": {
                    "generated_output": {
                        "type": "string",
                        "description": "Candidate answer produced by the shadow agent."
                    },
                    "gold_standard": {
                        "type": "string",
                        "description": "Human authored reference answer used as calibration target."
                    }
                },
                "required": ["generated_output", "gold_standard"]
            }
        })
    }

    pub fn handle_rpc(&self, request: McpRequest) -> McpResponse {
        match request.method.as_str() {
            "initialize" => McpResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id,
                result: Some(json!({
                    "protocolVersion": MCP_PROTOCOL_VERSION,
                    "capabilities": { "tools": {} },
                    "serverInfo": {
                        "name": "bgustswarm",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                })),
                error: None,
            },
            "notifications/initialized" | "notifications/cancelled" => McpResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id,
                result: Some(Value::Null),
                error: None,
            },
            "ping" => McpResponse {
                jsonrpc: "2.0".to_string(),
                id: request.id,
                result: Some(json!({})),
                error: None,
            },
            "tools/list" => {
                let schemas = Self::tool_schemas();
                let tools = vec![
                    (
                        "bgust_metacognition_profile",
                        "Get the user's 5-dimension Cognitive Profile & Core Heuristics",
                    ),
                    (
                        "bgust_metacognition_triage",
                        "Analyze problem statement and isolate root cause from noisy symptoms",
                    ),
                    (
                        "bgust_metacognition_compile_prompt",
                        "Compile rigid System Prompt for Analyst, Strategist, Creator, or Critic",
                    ),
                    (
                        "bgust_metacognition_critic_evaluate",
                        "Run Critic quality filter reflection loop and evaluate against zero-tolerance lines",
                    ),
                    (
                        "bgust_metacognition_shadow_calibrate",
                        "Run shadow calibration loop against human gold standard",
                    ),
                ]
                .into_iter()
                .map(|(name, description)| {
                    json!({
                        "name": name,
                        "description": description,
                        "inputSchema": schemas.get(name).cloned().unwrap_or_else(|| json!({
                            "type": "object",
                            "properties": {},
                            "required": []
                        }))
                    })
                })
                .collect::<Vec<Value>>();

                McpResponse {
                    jsonrpc: "2.0".to_string(),
                    id: request.id,
                    result: Some(json!({ "tools": tools })),
                    error: None,
                }
            }
            "tools/call" => {
                let params = request.params.unwrap_or(Value::Null);
                let tool_name = params
                    .get("name")
                    .and_then(|value| value.as_str())
                    .unwrap_or_default();
                let args = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({}));

                let tool_result = match tool_name {
                    "bgust_metacognition_profile" => json!(self.profile),
                    "bgust_metacognition_triage" => {
                        let stmt = args
                            .get("problem_statement")
                            .and_then(|value| value.as_str())
                            .unwrap_or("General Task");
                        json!({
                            "root_cause": format!("Isolated root cause for: {}", stmt),
                            "triage_filters": self.profile.triage_filters,
                            "rejected_patterns": self.profile.rejected_patterns,
                        })
                    }
                    "bgust_metacognition_compile_prompt" => {
                        let role_str = args
                            .get("agent_role")
                            .and_then(|value| value.as_str())
                            .unwrap_or("Critic");
                        let role = match role_str.to_lowercase().as_str() {
                            "analyst" => AgentRole::Analyst,
                            "strategist" => AgentRole::Strategist,
                            "creator" => AgentRole::Creator,
                            _ => AgentRole::Critic,
                        };
                        let ctx = args
                            .get("task_context")
                            .and_then(|value| value.as_str())
                            .unwrap_or("MCP Agent Task");
                        let prompt =
                            PromptCompiler::compile_system_prompt(&self.profile, role, ctx);
                        json!({ "system_prompt": prompt })
                    }
                    "bgust_metacognition_critic_evaluate" => {
                        let output = args
                            .get("generated_output")
                            .and_then(|value| value.as_str())
                            .unwrap_or_default();
                        let swarm = MetacognitiveSwarm::new(self.profile.clone());
                        let evaluation = swarm.evaluate_critic(output);
                        json!(evaluation)
                    }
                    "bgust_metacognition_shadow_calibrate" => {
                        let generated = args
                            .get("generated_output")
                            .and_then(|value| value.as_str());
                        let gold = args.get("gold_standard").and_then(|value| value.as_str());

                        match (generated, gold) {
                            (Some(generated_output), Some(gold_standard)) => {
                                let similarity_score = jaccard_similarity(generated_output, gold_standard);
                                let mut payload = json!({
                                    "status": "Calibrated",
                                    "similarity_score": similarity_score
                                });

                                if similarity_score < self.profile.stopping_condition_score {
                                    payload["prompt_patch"] = json!(format!(
                                        "Shadow calibration gap detected (similarity {:.4} < {:.2}). Reinforce strict modularity and zero-tolerance assertions.",
                                        similarity_score,
                                        self.profile.stopping_condition_score
                                    ));
                                }

                                payload
                            }
                            _ => {
                                return McpResponse {
                                    jsonrpc: "2.0".to_string(),
                                    id: request.id.clone(),
                                    result: None,
                                    error: Some(json!({
                                        "code": -32602,
                                        "message": "bgust_metacognition_shadow_calibrate requires both 'generated_output' and 'gold_standard'"
                                    })),
                                }
                            }
                        }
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
