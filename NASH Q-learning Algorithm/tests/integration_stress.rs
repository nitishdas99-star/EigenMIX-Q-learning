use nashq::{
    GameSpec, LearningRateSchedule, NashQLearner, PureEquilibriumMode, PureEquilibriumScanner,
    TransitionSample,
};

#[test]
fn stress_multiple_updates_dense_table() {
    let spec = GameSpec::new(1, 20, vec![8], 0.9, 1e-10).expect("valid spec");
    let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
    let schedule = LearningRateSchedule::Constant(0.1);
    let mut learner = NashQLearner::with_zero_q(spec.clone(), solver, schedule).expect("learner");

    for step in 0..200 {
        let state = step % spec.num_states;
        let next_state = (state + 1) % spec.num_states;
        let joint_action = vec![step % spec.action_counts[0]];
        let rewards = vec![(step as f64) * 0.01];
        let sample = TransitionSample {
            state,
            joint_action,
            rewards,
            next_state,
        };
        let outcome = learner.update(&sample);
        assert!(
            outcome.is_ok(),
            "stress update failed at step {step}: {outcome:?}"
        );
    }
}
