use nashq::{
    GameSpec, LearningRateSchedule, NashQLearner, PureEquilibriumMode, PureEquilibriumScanner,
    TransitionSample,
};

#[test]
fn single_player_matches_max_q_update_behavior() {
    let spec = GameSpec::new(1, 1, vec![3], 0.9, 1e-10).expect("valid spec");
    let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
    let schedule = LearningRateSchedule::Constant(1.0);
    let mut learner = NashQLearner::with_zero_q(spec.clone(), solver, schedule).expect("learner");

    // Next-state values for single player.
    let q = learner.q_mut_checked();
    q.set(0, 0, 0, 1.0).expect("set");
    q.set(0, 0, 1, 5.0).expect("set");
    q.set(0, 0, 2, 2.0).expect("set");

    let sample = TransitionSample {
        state: 0,
        joint_action: vec![2],
        rewards: vec![3.0],
        next_state: 0,
    };
    learner.update(&sample).expect("step");

    // alpha = 1 -> overwrite sampled slot with target r + beta * maxQ(next_state).
    let updated = learner.q().get(0, 0, 2).expect("q get");
    let expected = 3.0 + 0.9 * 5.0;
    assert!((updated - expected).abs() < spec.tolerance);
}

#[test]
fn invalid_sample_is_rejected() {
    let spec = GameSpec::new(2, 1, vec![2, 2], 0.9, 1e-10).expect("valid spec");
    let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
    let schedule = LearningRateSchedule::Constant(0.5);
    let mut learner = NashQLearner::with_zero_q(spec, solver, schedule).expect("learner");

    let bad_sample = TransitionSample {
        state: 0,
        joint_action: vec![0], // wrong length
        rewards: vec![1.0, 2.0],
        next_state: 0,
    };

    let result = learner.update(&bad_sample);
    assert!(result.is_err());
}
