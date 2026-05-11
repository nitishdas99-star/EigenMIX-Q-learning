use nashq::{EquilibriumSolver, GameSpec, PureEquilibriumMode, PureEquilibriumScanner, QTables};

#[test]
fn deterministic_tie_breaking_picks_lexicographically_smallest_joint_action() {
    let spec = GameSpec::new(2, 1, vec![2, 2], 0.95, 1e-10).expect("valid spec");
    let mut q = QTables::zeros(&spec).expect("q");

    // All joint actions have identical payoffs for all players.
    for idx in 0..4 {
        q.set(0, 0, idx, 1.0).expect("set");
        q.set(1, 0, idx, 1.0).expect("set");
    }

    let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
    let profile = solver.solve(&spec, &q, 0).expect("profile");
    assert_eq!(profile.selected_joint_action_index, Some(0));
}

#[test]
fn no_equilibrium_found_for_unmet_saddle_condition() {
    let spec = GameSpec::new(2, 1, vec![2, 2], 0.95, 1e-10).expect("valid spec");
    let mut q = QTables::zeros(&spec).expect("q");

    // Coordination-like game with no pure saddle under the paper condition.
    // Player 0
    q.set(0, 0, 0, 2.0).expect("set");
    q.set(0, 0, 1, 0.0).expect("set");
    q.set(0, 0, 2, 0.0).expect("set");
    q.set(0, 0, 3, 1.0).expect("set");
    // Player 1
    q.set(1, 0, 0, 2.0).expect("set");
    q.set(1, 0, 1, 0.0).expect("set");
    q.set(1, 0, 2, 0.0).expect("set");
    q.set(1, 0, 3, 1.0).expect("set");

    let solver = PureEquilibriumScanner::new(PureEquilibriumMode::Saddle);
    let result = solver.solve(&spec, &q, 0);
    assert!(result.is_err());
}
