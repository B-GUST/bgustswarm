use bgustswarm::profile::CognitiveProfile;
use bgustswarm::swarm::{MetacognitiveSwarm, SwarmTaskInput};

#[test]
fn test_metacognitive_swarm_execution() {
    let profile = CognitiveProfile::default_august_heuristics();
    let swarm = MetacognitiveSwarm::new(profile);

    let input = SwarmTaskInput {
        task_id: "task_001".to_string(),
        problem_statement: "Build a decoupled microservice for agent swarms".to_string(),
    };

    let result = swarm.execute_task(&input).expect("Swarm execution failed");
    assert_eq!(result.task_id, "task_001");
    assert!(result.critic_evaluation.passed);
    assert!(result.final_output.contains("Creator Output"));
}
