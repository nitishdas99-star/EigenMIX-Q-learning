use nashq::{
    GameSpec, LearningRateSchedule, NashQLearner, PureEquilibriumMode, PureEquilibriumScanner,
    TransitionSample,
};

#[test]
fn golden_global_optimum_update() {
    let spec = GameSpec::new(2, 1, vec![2, 2], 0.9, 1e-10).expect("valid spec");
    let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
    let schedule = LearningRateSchedule::Constant(0.5);
    let mut learner =
        NashQLearner::with_zero_q(spec.clone(), solver, schedule).expect("valid learner");

    // Player 0 stage payoffs at next state s'=0:
    // [ [5, 0],
    //   [1, 2] ]
    // Player 1 stage payoffs:
    // [ [4, 3],
    //   [0, 2] ]
    let q = learner.q_mut_checked();
    q.set(0, 0, 0, 5.0).expect("set q");
    q.set(0, 0, 1, 0.0).expect("set q");
    q.set(0, 0, 2, 1.0).expect("set q");
    q.set(0, 0, 3, 2.0).expect("set q");
    q.set(1, 0, 0, 4.0).expect("set q");
    q.set(1, 0, 1, 3.0).expect("set q");
    q.set(1, 0, 2, 0.0).expect("set q");
    q.set(1, 0, 3, 2.0).expect("set q");

    let sample = TransitionSample {
        state: 0,
        joint_action: vec![0, 0],
        rewards: vec![1.0, 2.0],
        next_state: 0,
    };

    let outcome = learner.update(&sample).expect("step should succeed");
    assert_eq!(outcome.joint_action_index, 0);
    assert_eq!(outcome.equilibrium.selected_joint_action_index, Some(0));

    // New values at sampled entry:
    // p0: (1-0.5)*5 + 0.5*(1 + 0.9*5) = 5.25
    // p1: (1-0.5)*4 + 0.5*(2 + 0.9*4) = 4.8
    let q = learner.q();
    let p0 = q.get(0, 0, 0).expect("q get");
    let p1 = q.get(1, 0, 0).expect("q get");
    assert!((p0 - 5.25).abs() < spec.tolerance);
    assert!((p1 - 4.8).abs() < spec.tolerance);

    // Unvisited entry unchanged.
    let untouched = q.get(0, 0, 1).expect("q get");
    assert!((untouched - 0.0).abs() < spec.tolerance);
}
