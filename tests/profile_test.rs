use bgustswarm::profile::CognitiveProfile;
use bgustswarm::prompt_compiler::{AgentRole, PromptCompiler};

#[test]
fn test_default_profile_heuristics() {
    let profile = CognitiveProfile::default_august_heuristics();
    assert_eq!(profile.id, "august_heuristics");
    assert_eq!(profile.stopping_condition_score, 0.92);
    assert_eq!(profile.zero_tolerance_lines.len(), 3);
}

#[test]
fn test_compile_system_prompt() {
    let profile = CognitiveProfile::default_august_heuristics();
    let prompt = PromptCompiler::compile_system_prompt(&profile, AgentRole::Critic, "Refactor data ingestion");
    assert!(prompt.contains("CRITIC"));
    assert!(prompt.contains("RED LINE"));
    assert!(prompt.contains("August"));
}
