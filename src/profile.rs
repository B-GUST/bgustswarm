use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ReasoningStyle {
    Deductive,
    Inductive,
    Abductive,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum OutputDensity {
    SurgicalDirect,
    ContextualizedAnalogy,
    TabularDetailed,
}

/// 5 Dimensions of Human Cognitive Autopsy Profile.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitiveProfile {
    pub id: String,
    pub owner_name: String,
    // 1. Problem Decomposition (Triage)
    pub triage_filters: Vec<String>,
    pub rejected_patterns: Vec<String>,
    // 2. Hypothesis & Strategy
    pub reasoning_style: ReasoningStyle,
    pub simplicity_bias: f64, // 0.0 (fast & pragmatic) to 1.0 (ultra elegant & decoupled)
    // 3. Risk & Error Tolerance
    pub zero_tolerance_lines: Vec<String>,
    pub stopping_condition_score: f64, // 0.0 to 1.0 quality threshold
    // 4. Prioritization Matrix
    pub priority_precedence: Vec<String>, // e.g. ["modularity", "security", "velocity"]
    // 5. Output Syntax & Tone
    pub output_density: OutputDensity,
    pub forbidden_phrases: Vec<String>,
}

impl CognitiveProfile {
    pub fn default_august_heuristics() -> Self {
        Self {
            id: "august_heuristics".to_string(),
            owner_name: "August".to_string(),
            triage_filters: vec![
                "Isolate root cause from noisy symptoms".to_string(),
                "Identify missing specifications before coding".to_string(),
            ],
            rejected_patterns: vec![
                "Monolithic coupled files over 500 lines".to_string(),
                "Silent try/catch or empty fallback blocks".to_string(),
                "Ad-hoc inline styles without design tokens".to_string(),
            ],
            reasoning_style: ReasoningStyle::Deductive,
            simplicity_bias: 0.90,
            zero_tolerance_lines: vec![
                "Never swallow runtime errors silently".to_string(),
                "Never guess proto/struct schemas without inspecting source".to_string(),
                "Never claim completion without test verification".to_string(),
            ],
            stopping_condition_score: 0.92,
            priority_precedence: vec![
                "Modularity & Strict Types".to_string(),
                "Security & Zero Secrets in Code".to_string(),
                "Performance & Offline Efficiency".to_string(),
            ],
            output_density: OutputDensity::SurgicalDirect,
            forbidden_phrases: vec![
                "I assume that".to_string(),
                "Quick fix for now".to_string(),
                "In my opinion".to_string(),
            ],
        }
    }
}
