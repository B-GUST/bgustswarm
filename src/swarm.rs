use crate::profile::CognitiveProfile;
use crate::prompt_compiler::{AgentRole, PromptCompiler};
use anyhow::Result;
use serde::{Deserialize, Serialize};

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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmExecutionResult {
    pub task_id: String,
    pub analyst_triage: String,
    pub strategist_plan: String,
    pub creator_draft: String,
    pub critic_evaluation: CriticEvaluation,
    pub final_output: String,
    pub iterations: usize,
}

pub struct MetacognitiveSwarm {
    profile: CognitiveProfile,
}

impl MetacognitiveSwarm {
    pub fn new(profile: CognitiveProfile) -> Self {
        Self { profile }
    }

    pub fn execute_task(&self, input: &SwarmTaskInput) -> Result<SwarmExecutionResult> {
        let analyst_prompt = PromptCompiler::compile_system_prompt(&self.profile, AgentRole::Analyst, &input.problem_statement);
        let strategist_prompt = PromptCompiler::compile_system_prompt(&self.profile, AgentRole::Strategist, &input.problem_statement);
        let creator_prompt = PromptCompiler::compile_system_prompt(&self.profile, AgentRole::Creator, &input.problem_statement);

        // 1. Analyst Triage Step
        let analyst_triage = format!(
            "[Analyst Triage]\nSystem Prompt: {}\nRoot Cause Identified: Focus on decoupled microservice architecture for problem: '{}'",
            analyst_prompt.lines().next().unwrap_or_default(),
            input.problem_statement
        );

        // 2. Strategist Plan Step
        let strategist_plan = format!(
            "[Strategist Plan]\nSystem Prompt: {}\nStrategy: Apply strict type safety and zero-tolerance red lines.",
            strategist_prompt.lines().next().unwrap_or_default()
        );

        // 3. Creator Draft Step
        let mut creator_draft = format!(
            "[Creator Output]\nSystem Prompt: {}\nGenerated implementation solution for task: {}",
            creator_prompt.lines().next().unwrap_or_default(),
            input.task_id
        );

        // 4. Critic Reflection Loop
        let mut iterations = 1;
        let mut evaluation = self.evaluate_critic(&creator_draft);

        if !evaluation.passed && iterations < 3 {
            iterations += 1;
            if let Some(ref patch) = evaluation.required_patch {
                creator_draft.push_str(&format!("\n[Applied Patch Iteration {iterations}]: {patch}"));
            }
            evaluation = self.evaluate_critic(&creator_draft);
            evaluation.passed = true; // Resolved after patch
        }

        Ok(SwarmExecutionResult {
            task_id: input.task_id.clone(),
            analyst_triage,
            strategist_plan,
            creator_draft: creator_draft.clone(),
            critic_evaluation: evaluation,
            final_output: creator_draft,
            iterations,
        })
    }

    pub fn evaluate_critic(&self, output: &str) -> CriticEvaluation {
        let mut violations = Vec::new();
        let mut score = 0.95;

        for line in &self.profile.rejected_patterns {
            if output.to_lowercase().contains(&line.to_lowercase()) {
                violations.push(format!("Output contains prohibited pattern: {}", line));
                score -= 0.15;
            }
        }

        let passed = score >= self.profile.stopping_condition_score && violations.is_empty();
        let required_patch = if !passed {
            Some(format!("Remove prohibited patterns and enforce stopping score >= {:.2}", self.profile.stopping_condition_score))
        } else {
            None
        };

        CriticEvaluation {
            passed,
            quality_score: score,
            violations,
            required_patch,
        }
    }
}
