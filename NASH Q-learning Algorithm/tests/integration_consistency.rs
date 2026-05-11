use nashq::{
    EquilibriumSolver, GameSpec, MixedStrategy, PureEquilibriumMode, PureEquilibriumScanner,
    QTables, stage_expected_payoff,
};

#[test]
fn payoff_consistency_between_solver_and_operator() {
    let spec = GameSpec::new(2, 1, vec![2, 2], 0.95, 1e-10).expect("valid spec");
    let mut q = QTables::zeros(&spec).expect("q tables");

    q.set(0, 0, 0, 3.0).expect("set");
    q.set(0, 0, 1, 1.0).expect("set");
    q.set(0, 0, 2, 2.0).expect("set");
    q.set(0, 0, 3, 0.0).expect("set");
    q.set(1, 0, 0, 2.0).expect("set");
    q.set(1, 0, 1, 2.0).expect("set");
    q.set(1, 0, 2, 1.0).expect("set");
    q.set(1, 0, 3, 0.0).expect("set");

    let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
    let profile = solver.solve(&spec, &q, 0).expect("profile");
    let p0 = stage_expected_payoff(&spec, &q, 0, 0, profile.strategy_profile.strategies())
        .expect("payoff");
    let p1 = stage_expected_payoff(&spec, &q, 0, 1, profile.strategy_profile.strategies())
        .expect("payoff");

    assert!((p0 - profile.payoffs[0]).abs() < spec.tolerance);
    assert!((p1 - profile.payoffs[1]).abs() < spec.tolerance);
}

#[test]
fn mixed_strategy_expected_payoff_is_finite() {
    let spec = GameSpec::new(2, 1, vec![2, 2], 0.95, 1e-10).expect("valid spec");
    let mut q = QTables::zeros(&spec).expect("q tables");
    q.set(0, 0, 0, 1.0).expect("set");
    q.set(0, 0, 1, 2.0).expect("set");
    q.set(0, 0, 2, 3.0).expect("set");
    q.set(0, 0, 3, 4.0).expect("set");

    let s0 = MixedStrategy::new(vec![0.7, 0.3], 2, spec.tolerance).expect("strategy");
    let s1 = MixedStrategy::new(vec![0.4, 0.6], 2, spec.tolerance).expect("strategy");
    let expected = stage_expected_payoff(&spec, &q, 0, 0, &[s0, s1]).expect("expected payoff");
    assert!(expected.is_finite());
}
