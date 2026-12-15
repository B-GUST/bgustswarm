use crate::profile::CognitiveProfile;
use crate::prompt_compiler::{AgentRole, PromptCompiler};
use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeSet;
use std::time::Duration;

/// Default base URL of the `bgustinfer` OpenAI-compatible backend.
pub const DEFAULT_INFER_URL: &str = "http://127.0.0.1:8000";
/// Default model requested to `bgustinfer`.
pub const DEFAULT_INFER_MODEL: &str = "bgust-default";
/// Default number of Critic/Creator refinement rounds.
pub const DEFAULT_MAX_ITERATIONS: usize = 3;
/// Timeout applied to every inference call.
pub const DEFAULT_INFER_TIMEOUT_SECS: u64 = 30;

const BASE_QUALITY_SCORE: f64 = 0.95;
const REJECTED_PATTERN_PENALTY: f64 = 0.15;
const ZERO_TOLERANCE_PENALTY: f64 = 0.25;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmTaskInput {
    pub task_id: String,
    pub problem_statement: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CriticEvaluation {
    pub passed: bool,
    pub quality_score: f64,
    pub violations: Vec<String>,
    pub required_patch: Option<String>,
}

/// One auditable step of the swarm execution (analyst, strategist, creator, critic).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmTraceStep {
    pub step: String,
    pub iteration: usize,
    pub passed: Option<bool>,
    pub quality_score: Option<f64>,
    pub violations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmExecutionResult {
    pub task_id: String,
    pub analyst_triage: String,
    pub strategist_plan: String,
    pub creator_draft: String,
    pub critic_evaluation: CriticEvaluation,
    pub final_output: String,
    pub iterations: usize,
    pub trace: Vec<SwarmTraceStep>,
}

#[derive(Debug, Deserialize)]
struct ChatCompletionMessage {
    content: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ChatCompletionChoice {
    message: Option<ChatCompletionMessage>,
}

#[derive(Debug, Deserialize)]
struct ChatCompletionResponse {
    choices: Option<Vec<ChatCompletionChoice>>,
}

pub struct MetacognitiveSwarm {
    profile: CognitiveProfile,
    infer_url: Option<String>,
    model: Option<String>,
    max_iterations: Option<usize>,
}

impl MetacognitiveSwarm {
    pub fn new(profile: CognitiveProfile) -> Self {
        Self {
            profile,
            infer_url: None,
            model: None,
            max_iterations: None,
        }
    }

    /// Overrides the inference backend base URL (used by tests and by explicit deployments).
    pub fn with_infer_url(mut self, url: impl Into<String>) -> Self {
        self.infer_url = Some(url.into());
        self
    }

    /// Overrides the model requested against `bgustinfer`.
    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// Overrides the maximum number of Critic/Creator refinement rounds.
    pub fn with_max_iterations(mut self, max_iterations: usize) -> Self {
        self.max_iterations = Some(max_iterations);
        self
    }

    fn infer_base_url(&self) -> String {
        let raw = self.infer_url.clone().unwrap_or_else(|| {
            std::env::var("BGUST_INFER_URL").unwrap_or_else(|_| DEFAULT_INFER_URL.to_string())
        });
        raw.trim_end_matches('/').to_string()
    }

    fn model_name(&self) -> String {
        self.model.clone().unwrap_or_else(|| {
            std::env::var("BGUST_SWARM_MODEL").unwrap_or_else(|_| DEFAULT_INFER_MODEL.to_string())
        })
    }

    fn max_iterations(&self) -> usize {
        self.max_iterations.unwrap_or_else(|| {
            std::env::var("BGUST_SWARM_MAX_ITERATIONS")
                .ok()
                .and_then(|raw| raw.trim().parse::<usize>().ok())
                .filter(|value| *value > 0)
                .unwrap_or(DEFAULT_MAX_ITERATIONS)
        })
    }

    /// Performs a single `POST {BGUST_INFER_URL}/v1/chat/completions` call against `bgustinfer`.
    ///
    /// Returns an error (never a fabricated answer) when the backend is unreachable,
    /// answers with a non-2xx status or returns an empty completion.
    async fn chat_completion(&self, system_prompt: &str, user_prompt: &str) -> Result<String> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(DEFAULT_INFER_TIMEOUT_SECS))
            .build()
            .context("failed to build the HTTP client used to reach bgustinfer")?;

        let url = format!("{}/v1/chat/completions", self.infer_base_url());
        let payload = json!({
            "model": self.model_name(),
            "messages": [
                { "role": "system", "content": system_prompt },
                { "role": "user", "content": user_prompt }
            ]
        });

        let mut request = client.post(url.as_str()).json(&payload);
        if let Ok(token) = std::env::var("BGUST_SERVICE_TOKEN") {
            let token = token.trim();
            if !token.is_empty() {
                request = request.bearer_auth(token);
            }
        }

        let response = request
            .send()
            .await
            .with_context(|| format!("inference request to {} could not be delivered", url))?;

        let status = response.status();
        if !status.is_success() {
            let detail = response.text().await.unwrap_or_default();
            return Err(anyhow!(
                "inference backend {} answered with status {}: {}",
                url,
                status,
                detail.trim()
            ));
        }

        let parsed: ChatCompletionResponse = response
            .json()
            .await
            .context("inference backend returned a body that is not a valid chat completion")?;

        let content = parsed
            .choices
            .as_ref()
            .and_then(|choices| choices.first())
            .and_then(|choice| choice.message.as_ref())
            .and_then(|message| message.content.clone())
            .unwrap_or_default();

        if content.trim().is_empty() {
            return Err(anyhow!(
                "inference backend {} returned an empty completion",
                url
            ));
        }

        Ok(content)
    }

    /// Runs one agent role against `bgustinfer`, optionally feeding back the Critic patch.
    async fn invoke_role(
        &self,
        role: &AgentRole,
        problem_statement: &str,
        required_patch: Option<&str>,
    ) -> Result<String> {
        let system_prompt =
            PromptCompiler::compile_system_prompt(&self.profile, role.clone(), problem_statement);
        let user_prompt = match required_patch {
            Some(patch) => format!(
                "{}\n\nCRITIC FEEDBACK — APPLY THE FOLLOWING PATCH:\n{}",
                problem_statement, patch
            ),
            None => problem_statement.to_string(),
        };

        self.chat_completion(&system_prompt, &user_prompt).await
    }

    /// Executes the full metacognitive swarm against the real inference backend.
    ///
    /// The Critic evaluation is deterministic and local; the refinement loop re-invokes the
    /// Creator until the stopping condition is met or `max_iterations` is exhausted. If the
    /// threshold is not reached the evaluation stays `passed = false`.
    pub async fn execute_task(&self, input: &SwarmTaskInput) -> Result<SwarmExecutionResult> {
        let mut trace: Vec<SwarmTraceStep> = Vec::new();

        // 1. Analyst Triage Step
        let analyst_triage = self
            .invoke_role(&AgentRole::Analyst, &input.problem_statement, None)
            .await
            .context("the Analyst role could not be executed against the inference backend")?;
        trace.push(SwarmTraceStep {
            step: "Analyst".to_string(),
            iteration: 0,
            passed: None,
            quality_score: None,
            violations: Vec::new(),
        });

        // 2. Strategist Plan Step
        let strategist_plan = self
            .invoke_role(&AgentRole::Strategist, &input.problem_statement, None)
            .await
            .context("the Strategist role could not be executed against the inference backend")?;
        trace.push(SwarmTraceStep {
            step: "Strategist".to_string(),
            iteration: 0,
            passed: None,
            quality_score: None,
            violations: Vec::new(),
        });

        // 3. Creator Draft Step
        let mut iterations: usize = 1;
        let mut creator_draft = self
            .invoke_role(&AgentRole::Creator, &input.problem_statement, None)
            .await
            .context("the Creator role could not be executed against the inference backend")?;
        trace.push(SwarmTraceStep {
            step: "Creator".to_string(),
            iteration: iterations,
            passed: None,
            quality_score: None,
            violations: Vec::new(),
        });

        // 4. Critic Reflection Loop (real refinement, no forced pass)
        let max_iterations = self.max_iterations();
        let mut evaluation = self.evaluate_critic(&creator_draft);
        trace.push(SwarmTraceStep {
            step: "Critic".to_string(),
            iteration: iterations,
            passed: Some(evaluation.passed),
            quality_score: Some(evaluation.quality_score),
            violations: evaluation.violations.clone(),
        });

        while !evaluation.passed && iterations < max_iterations {
            let patch = evaluation.required_patch.clone().unwrap_or_else(|| {
                format!(
                    "Rewrite the draft so it respects the zero-tolerance lines and reaches the stopping score >= {:.2}.",
                    self.profile.stopping_condition_score
                )
            });

            iterations += 1;
            creator_draft = self
                .invoke_role(&AgentRole::Creator, &input.problem_statement, Some(patch.as_str()))
                .await
                .with_context(|| {
                    format!(
                        "the Creator refinement (iteration {}) could not be executed against the inference backend",
                        iterations
                    )
                })?;
            trace.push(SwarmTraceStep {
                step: "Creator".to_string(),
                iteration: iterations,
                passed: None,
                quality_score: None,
                violations: Vec::new(),
            });

            evaluation = self.evaluate_critic(&creator_draft);
            trace.push(SwarmTraceStep {
                step: "Critic".to_string(),
                iteration: iterations,
                passed: Some(evaluation.passed),
                quality_score: Some(evaluation.quality_score),
                violations: evaluation.violations.clone(),
            });
        }

        Ok(SwarmExecutionResult {
            task_id: input.task_id.clone(),
            analyst_triage,
            strategist_plan,
            creator_draft: creator_draft.clone(),
            critic_evaluation: evaluation,
            final_output: creator_draft,
            iterations,
            trace,
        })
    }

    /// Deterministic and pure quality filter used by the Critic.
    pub fn evaluate_critic(&self, output: &str) -> CriticEvaluation {
        let trimmed = output.trim();
        let mut violations: Vec<String> = Vec::new();

        if trimmed.is_empty() {
            violations.push("Output is empty".to_string());
            return CriticEvaluation {
                passed: false,
                quality_score: 0.0,
                violations,
                required_patch: Some(format!(
                    "Produce a non-empty answer that respects the zero-tolerance lines and the stopping score >= {:.2}.",
                    self.profile.stopping_condition_score
                )),
            };
        }

        let haystack = trimmed.to_lowercase();
        let mut score = BASE_QUALITY_SCORE;

        for pattern in &self.profile.rejected_patterns {
            let needle = pattern.trim().to_lowercase();
            if !needle.is_empty() && haystack.contains(&needle) {
                violations.push(format!("Output contains prohibited pattern: {}", pattern));
                score -= REJECTED_PATTERN_PENALTY;
            }
        }

        for line in &self.profile.zero_tolerance_lines {
            let needle = line.trim().to_lowercase();
            if !needle.is_empty() && haystack.contains(&needle) {
                violations.push(format!("Output violates zero-tolerance line: {}", line));
                score -= ZERO_TOLERANCE_PENALTY;
            }
        }

        score = score.clamp(0.0, 1.0);
        let passed = score >= self.profile.stopping_condition_score && violations.is_empty();
        let required_patch = if passed {
            None
        } else {
            Some(format!(
                "Fix the following violations ({}) and enforce the stopping score >= {:.2}.",
                violations.join("; "),
                self.profile.stopping_condition_score
            ))
        };

        CriticEvaluation {
            passed,
            quality_score: score,
            violations,
            required_patch,
        }
    }
}

/// Normalized token set used by the shadow calibration similarity metric.
fn normalize_tokens(text: &str) -> BTreeSet<String> {
    text.split(|character: char| !character.is_alphanumeric())
        .map(|token| token.trim().to_lowercase())
        .filter(|token| !token.is_empty())
        .collect()
}

/// Jaccard similarity over normalized tokens (1.0 = identical, 0.0 = disjoint).
pub fn jaccard_similarity(left: &str, right: &str) -> f64 {
    let left_tokens = normalize_tokens(left);
    let right_tokens = normalize_tokens(right);

    if left_tokens.is_empty() || right_tokens.is_empty() {
        return 0.0;
    }

    let intersection = left_tokens.intersection(&right_tokens).count();
    let union = left_tokens.union(&right_tokens).count();
    if union == 0 {
        return 0.0;
    }

    let raw = intersection as f64 / union as f64;
    (raw * 10_000.0).round() / 10_000.0
}
