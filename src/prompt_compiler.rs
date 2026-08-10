use crate::profile::CognitiveProfile;

#[derive(Debug, Clone)]
pub enum AgentRole {
    Analyst,
    Strategist,
    Creator,
    Critic,
}

pub struct PromptCompiler;

impl PromptCompiler {
    pub fn compile_system_prompt(profile: &CognitiveProfile, role: AgentRole, task_context: &str) -> String {
        let role_str = match role {
            AgentRole::Analyst => "ANALYST (Triage & Root Cause Deconstruction)",
            AgentRole::Strategist => "STRATEGIST (Heuristic Formulation & Omission Analysis)",
            AgentRole::Creator => "CREATOR (Surgical Architecture & Clean Code Generation)",
            AgentRole::Critic => "CRITIC (Quality Filter, Zero Tolerance Enforcement & Reflection)",
        };

        let priorities = profile.priority_precedence.join(" > ");
        let zero_tolerance = profile
            .zero_tolerance_lines
            .iter()
            .map(|line| format!("- RED LINE: {}", line))
            .collect::<Vec<_>>()
            .join("\n");
        let rejected = profile
            .rejected_patterns
            .iter()
            .map(|p| format!("- PROHIBITED PATTERN: {}", p))
            .collect::<Vec<_>>()
            .join("\n");

        format!(
            "[SYSTEM PROMPT - ROLE: {role_str}]\n\
            Persona: You represent the cognitive persona of '{owner}'. You execute decisions with strict type safety and zero fluff.\n\n\
            CORE HEURISTICS & PRECEDENCE:\n\
            Priority Order: {priorities}\n\
            Reasoning Style: {:?}\n\
            Simplicity Bias: {:.2}\n\n\
            STRICT ZERO TOLERANCE CONSTRAINTS:\n\
            {zero_tolerance}\n\n\
            FORBIDDEN ANTI-PATTERNS:\n\
            {rejected}\n\n\
            STOPPING CONDITION SCORE: >= {:.2}\n\
            OUTPUT SYNTAX DENSITY: {:?}\n\n\
            TASK CONTEXT:\n\
            {task_context}\n",
            profile.reasoning_style,
            profile.simplicity_bias,
            profile.stopping_condition_score,
            profile.output_density,
            owner = profile.owner_name,
        )
    }
}
