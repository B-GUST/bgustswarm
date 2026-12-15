use bgustswarm::profile::CognitiveProfile;
use bgustswarm::swarm::{MetacognitiveSwarm, SwarmTaskInput};

fn build_swarm() -> MetacognitiveSwarm {
    MetacognitiveSwarm::new(CognitiveProfile::default_august_heuristics())
}

#[test]
fn test_evaluate_critic_rejects_prohibited_patterns() {
    let swarm = build_swarm();
    let evaluation = swarm.evaluate_critic("Root cause: Monolithic coupled files over 500 lines.");

    assert!(!evaluation.passed);
    assert!(evaluation.quality_score < 0.92);
    assert!(evaluation
        .violations
        .iter()
        .any(|violation| violation.contains("Monolithic coupled files over 500 lines")));
    assert!(evaluation.required_patch.is_some());
}

#[test]
fn test_evaluate_critic_rejects_zero_tolerance_lines() {
    let swarm = build_swarm();
    let evaluation = swarm.evaluate_critic("Never swallow runtime errors silently.");

    assert!(!evaluation.passed);
    assert!(evaluation.quality_score < 0.92);
    assert!(evaluation
        .violations
        .iter()
        .any(|violation| violation.contains("zero-tolerance")));
}

#[test]
fn test_evaluate_critic_empty_output_scores_zero() {
    let swarm = build_swarm();
    let evaluation = swarm.evaluate_critic("   \n\t  ");

    assert_eq!(evaluation.quality_score, 0.0);
    assert!(!evaluation.passed);
    assert!(!evaluation.violations.is_empty());
}

#[test]
fn test_evaluate_critic_accepts_clean_output() {
    let swarm = build_swarm();
    let evaluation =
        swarm.evaluate_critic("Clean modular design with strict types and explicit error handling.");

    assert!(evaluation.passed);
    assert!(evaluation.quality_score >= 0.92);
    assert!(evaluation.violations.is_empty());
    assert!(evaluation.required_patch.is_none());
}

#[tokio::test]
async fn test_execute_task_fails_honestly_when_inference_backend_is_unreachable() {
    std::env::set_var("BGUST_INFER_URL", "http://127.0.0.1:1");

    let swarm = build_swarm();
    let input = SwarmTaskInput {
        task_id: "task_001".to_string(),
        problem_statement: "Build a decoupled microservice for agent swarms".to_string(),
    };

    let result = swarm.execute_task(&input).await;

    std::env::remove_var("BGUST_INFER_URL");

    assert!(
        result.is_err(),
        "execute_task must never fake a successful execution when the inference backend is unreachable"
    );
    let error = result.expect_err("an honest error is expected");
    assert!(!error.to_string().is_empty());
}
