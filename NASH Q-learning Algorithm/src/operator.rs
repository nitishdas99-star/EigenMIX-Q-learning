use crate::core::{
    GameSpec, NashQError, PlayerIndex, StateIndex, TransitionSample, validate_learning_rate,
};
use crate::equilibrium::{EquilibriumProfile, EquilibriumSolver};
use crate::strategy::{MixedStrategy, StrategyProfile};
use crate::table::{QTables, encode_joint_action};

/// Target bundle produced from one sampled transition.
#[derive(Clone, Debug, PartialEq)]
pub struct NashTargets {
    /// Equilibrium payoffs at next state.
    pub next_payoffs: Vec<f64>,
    /// Bellman sample targets per player.
    pub targets: Vec<f64>,
    /// Full equilibrium output used for target computation.
    pub equilibrium: EquilibriumProfile,
}

/// Computes next-state equilibrium payoffs and Bellman sample targets.
pub fn compute_targets<S: EquilibriumSolver>(
    spec: &GameSpec,
    q: &QTables,
    solver: &S,
    sample: &TransitionSample,
) -> Result<NashTargets, NashQError> {
    sample.validate(spec)?;
    validate_q_shape(spec, q)?;

    let equilibrium = solver.solve(spec, q, sample.next_state)?;
    equilibrium.validate(spec)?;
    if equilibrium.payoffs.len() != spec.num_players {
        return Err(NashQError::DimensionMismatch);
    }
    if equilibrium.payoffs.iter().any(|v| !v.is_finite()) {
        return Err(NashQError::NonFiniteFloat);
    }

    let next_payoffs = equilibrium.payoffs.clone();
    let mut targets = Vec::with_capacity(spec.num_players);
    for (k, next_payoff) in next_payoffs
        .iter()
        .copied()
        .enumerate()
        .take(spec.num_players)
    {
        let target = sample.rewards[k] + spec.discount * next_payoff;
        if !target.is_finite() {
            return Err(NashQError::NonFiniteFloat);
        }
        targets.push(target);
    }

    Ok(NashTargets {
        next_payoffs,
        targets,
        equilibrium,
    })
}

/// Applies single-entry asynchronous updates for all players.
pub fn apply_async_update(
    spec: &GameSpec,
    q: &mut QTables,
    sample: &TransitionSample,
    joint_action_index: usize,
    alpha: f64,
    targets: &[f64],
) -> Result<Vec<f64>, NashQError> {
    sample.validate(spec)?;
    validate_q_shape(spec, q)?;
    validate_learning_rate(alpha)?;

    if joint_action_index >= spec.joint_action_count() {
        return Err(NashQError::JointActionOutOfBounds);
    }
    if targets.len() != spec.num_players {
        return Err(NashQError::DimensionMismatch);
    }
    if targets.iter().any(|t| !t.is_finite()) {
        return Err(NashQError::NonFiniteFloat);
    }

    let mut updated_values = Vec::with_capacity(spec.num_players);
    for (k, target) in targets.iter().copied().enumerate().take(spec.num_players) {
        let old_q = q.get(k, sample.state, joint_action_index)?;
        let updated = old_q + alpha * (target - old_q);
        if !updated.is_finite() {
            return Err(NashQError::NonFiniteFloat);
        }
        q.set(k, sample.state, joint_action_index, updated)?;
        updated_values.push(updated);
    }

    Ok(updated_values)
}

/// One-shot Nash Q update: compute targets from solver, then apply async update.
pub fn nashq_update<S: EquilibriumSolver>(
    spec: &GameSpec,
    q: &mut QTables,
    solver: &S,
    sample: &TransitionSample,
    alpha: f64,
) -> Result<Vec<f64>, NashQError> {
    sample.validate(spec)?;
    let joint_action_index = encode_joint_action(spec, &sample.joint_action)?;
    let targets = compute_targets(spec, q, solver, sample)?;
    apply_async_update(spec, q, sample, joint_action_index, alpha, &targets.targets)
}

/// Computes expected stage-game payoff for one player from mixed strategies.
pub fn stage_expected_payoff(
    spec: &GameSpec,
    q: &QTables,
    state: StateIndex,
    player: PlayerIndex,
    strategies: &[MixedStrategy],
) -> Result<f64, NashQError> {
    let profile = StrategyProfile::new(spec, strategies.to_vec())?;
    profile.expected_payoff(spec, q, player, state)
}

fn validate_q_shape(spec: &GameSpec, q: &QTables) -> Result<(), NashQError> {
    let shape = q.shape();
    if shape.num_players != spec.num_players
        || shape.num_states != spec.num_states
        || shape.joint_action_count != spec.joint_action_count()
    {
        return Err(NashQError::DimensionMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::equilibrium::{PureEquilibriumMode, PureEquilibriumScanner};
    use approx::assert_abs_diff_eq;
    use proptest::prelude::*;

    fn spec_2p() -> GameSpec {
        GameSpec::new(2, 1, vec![2, 2], 0.9, 1e-10).expect("spec")
    }

    #[test]
    fn compute_targets_global_hand_checked() {
        let spec = spec_2p();
        let mut q = QTables::zeros(&spec).expect("q");
        // Global optimum at index 0 with payoffs [5,4].
        q.set(0, 0, 0, 5.0).expect("set");
        q.set(0, 0, 1, 0.0).expect("set");
        q.set(0, 0, 2, 1.0).expect("set");
        q.set(0, 0, 3, 2.0).expect("set");
        q.set(1, 0, 0, 4.0).expect("set");
        q.set(1, 0, 1, 3.0).expect("set");
        q.set(1, 0, 2, 0.0).expect("set");
        q.set(1, 0, 3, 2.0).expect("set");

        let sample = TransitionSample {
            state: 0,
            joint_action: vec![0, 0],
            rewards: vec![1.0, 2.0],
            next_state: 0,
        };
        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
        let nt = compute_targets(&spec, &q, &solver, &sample).expect("targets");
        assert_eq!(nt.next_payoffs, vec![5.0, 4.0]);
        assert_abs_diff_eq!(nt.targets[0], 1.0 + 0.9 * 5.0, epsilon = 1e-12);
        assert_abs_diff_eq!(nt.targets[1], 2.0 + 0.9 * 4.0, epsilon = 1e-12);
    }

    #[test]
    fn apply_update_alpha_half_hand_checked() {
        let spec = spec_2p();
        let mut q = QTables::zeros(&spec).expect("q");
        q.set(0, 0, 0, 10.0).expect("set");
        q.set(1, 0, 0, -2.0).expect("set");
        let sample = TransitionSample {
            state: 0,
            joint_action: vec![0, 0],
            rewards: vec![0.0, 0.0],
            next_state: 0,
        };
        let updated =
            apply_async_update(&spec, &mut q, &sample, 0, 0.5, &[14.0, 2.0]).expect("apply");
        assert_abs_diff_eq!(updated[0], 12.0, epsilon = 1e-12);
        assert_abs_diff_eq!(updated[1], 0.0, epsilon = 1e-12);
    }

    #[test]
    fn apply_update_alpha_zero_no_change() {
        let spec = spec_2p();
        let mut q = QTables::zeros(&spec).expect("q");
        q.set(0, 0, 0, 3.0).expect("set");
        q.set(1, 0, 0, 4.0).expect("set");
        let before0 = q.get(0, 0, 0).expect("get");
        let before1 = q.get(1, 0, 0).expect("get");
        let sample = TransitionSample {
            state: 0,
            joint_action: vec![0, 0],
            rewards: vec![0.0, 0.0],
            next_state: 0,
        };
        let _ = apply_async_update(&spec, &mut q, &sample, 0, 0.0, &[100.0, -50.0]).expect("apply");
        assert_abs_diff_eq!(q.get(0, 0, 0).expect("get"), before0, epsilon = 1e-12);
        assert_abs_diff_eq!(q.get(1, 0, 0).expect("get"), before1, epsilon = 1e-12);
    }

    #[test]
    fn apply_update_alpha_one_replaces_value() {
        let spec = spec_2p();
        let mut q = QTables::zeros(&spec).expect("q");
        q.set(0, 0, 0, 3.0).expect("set");
        q.set(1, 0, 0, 4.0).expect("set");
        let sample = TransitionSample {
            state: 0,
            joint_action: vec![0, 0],
            rewards: vec![0.0, 0.0],
            next_state: 0,
        };
        let _ = apply_async_update(&spec, &mut q, &sample, 0, 1.0, &[7.0, 8.0]).expect("apply");
        assert_abs_diff_eq!(q.get(0, 0, 0).expect("get"), 7.0, epsilon = 1e-12);
        assert_abs_diff_eq!(q.get(1, 0, 0).expect("get"), 8.0, epsilon = 1e-12);
    }

    #[test]
    fn update_only_visited_joint_action() {
        let spec = spec_2p();
        let mut q = QTables::zeros(&spec).expect("q");
        q.set(0, 0, 1, 2.0).expect("set");
        q.set(1, 0, 1, 2.0).expect("set");
        q.set(0, 0, 2, 9.0).expect("set");
        q.set(1, 0, 2, -4.0).expect("set");
        let sample = TransitionSample {
            state: 0,
            joint_action: vec![1, 0], // index 1 in little-endian for [2,2]
            rewards: vec![0.0, 0.0],
            next_state: 0,
        };
        let _ = apply_async_update(&spec, &mut q, &sample, 1, 0.5, &[4.0, 6.0]).expect("apply");
        // Index 1 changes.
        assert_abs_diff_eq!(q.get(0, 0, 1).expect("get"), 3.0, epsilon = 1e-12);
        assert_abs_diff_eq!(q.get(1, 0, 1).expect("get"), 4.0, epsilon = 1e-12);
        // Index 2 unchanged.
        assert_abs_diff_eq!(q.get(0, 0, 2).expect("get"), 9.0, epsilon = 1e-12);
        assert_abs_diff_eq!(q.get(1, 0, 2).expect("get"), -4.0, epsilon = 1e-12);
    }

    #[test]
    fn reject_invalid_alpha_negative() {
        let spec = spec_2p();
        let mut q = QTables::zeros(&spec).expect("q");
        let sample = TransitionSample {
            state: 0,
            joint_action: vec![0, 0],
            rewards: vec![0.0, 0.0],
            next_state: 0,
        };
        let err =
            apply_async_update(&spec, &mut q, &sample, 0, -0.1, &[0.0, 0.0]).expect_err("invalid");
        assert_eq!(err, NashQError::InvalidLearningRate);
    }

    #[test]
    fn reject_invalid_alpha_nan() {
        let spec = spec_2p();
        let mut q = QTables::zeros(&spec).expect("q");
        let sample = TransitionSample {
            state: 0,
            joint_action: vec![0, 0],
            rewards: vec![0.0, 0.0],
            next_state: 0,
        };
        let err = apply_async_update(&spec, &mut q, &sample, 0, f64::NAN, &[0.0, 0.0])
            .expect_err("invalid");
        assert_eq!(err, NashQError::InvalidLearningRate);
    }

    #[derive(Clone, Debug)]
    struct FailingSolver;

    impl EquilibriumSolver for FailingSolver {
        fn solve(
            &self,
            _spec: &GameSpec,
            _q: &QTables,
            _state: usize,
        ) -> Result<EquilibriumProfile, NashQError> {
            Err(NashQError::NoEquilibriumFound)
        }
    }

    #[test]
    fn solver_failure_leaves_q_unchanged() {
        let spec = spec_2p();
        let mut q = QTables::zeros(&spec).expect("q");
        q.set(0, 0, 0, 2.0).expect("set");
        q.set(1, 0, 0, 3.0).expect("set");
        let before = q.clone();

        let sample = TransitionSample {
            state: 0,
            joint_action: vec![0, 0],
            rewards: vec![1.0, 1.0],
            next_state: 0,
        };

        let solver = FailingSolver;
        let err =
            nashq_update(&spec, &mut q, &solver, &sample, 0.5).expect_err("solver should fail");
        assert_eq!(err, NashQError::NoEquilibriumFound);
        assert_eq!(q, before);
    }

    #[test]
    fn dimension_mismatch_targets_rejected() {
        let spec = spec_2p();
        let mut q = QTables::zeros(&spec).expect("q");
        let sample = TransitionSample {
            state: 0,
            joint_action: vec![0, 0],
            rewards: vec![0.0, 0.0],
            next_state: 0,
        };
        let err =
            apply_async_update(&spec, &mut q, &sample, 0, 0.2, &[1.0]).expect_err("dim mismatch");
        assert_eq!(err, NashQError::DimensionMismatch);
    }

    proptest! {
        #[test]
        fn prop_alpha_in_unit_interval_update_between_old_and_target(
            old in -1000.0f64..1000.0,
            target in -1000.0f64..1000.0,
            alpha in 0.0f64..1.0
        ) {
            let spec = GameSpec::new(1, 1, vec![1], 0.9, 1e-10).expect("spec");
            let mut q = QTables::zeros(&spec).expect("q");
            q.set(0, 0, 0, old).expect("set");
            let sample = TransitionSample {
                state: 0,
                joint_action: vec![0],
                rewards: vec![0.0],
                next_state: 0,
            };
            let updated = apply_async_update(&spec, &mut q, &sample, 0, alpha, &[target]).expect("apply")[0];
            let lo = old.min(target);
            let hi = old.max(target);
            prop_assert!(updated >= lo - 1e-10);
            prop_assert!(updated <= hi + 1e-10);
        }

        #[test]
        fn prop_alpha_zero_unchanged(old in -1000.0f64..1000.0, target in -1000.0f64..1000.0) {
            let spec = GameSpec::new(1, 1, vec![1], 0.9, 1e-10).expect("spec");
            let mut q = QTables::zeros(&spec).expect("q");
            q.set(0, 0, 0, old).expect("set");
            let sample = TransitionSample {
                state: 0,
                joint_action: vec![0],
                rewards: vec![0.0],
                next_state: 0,
            };
            let updated = apply_async_update(&spec, &mut q, &sample, 0, 0.0, &[target]).expect("apply")[0];
            prop_assert!((updated - old).abs() <= 1e-10);
        }

        #[test]
        fn prop_alpha_one_replaced(old in -1000.0f64..1000.0, target in -1000.0f64..1000.0) {
            let spec = GameSpec::new(1, 1, vec![1], 0.9, 1e-10).expect("spec");
            let mut q = QTables::zeros(&spec).expect("q");
            q.set(0, 0, 0, old).expect("set");
            let sample = TransitionSample {
                state: 0,
                joint_action: vec![0],
                rewards: vec![0.0],
                next_state: 0,
            };
            let updated = apply_async_update(&spec, &mut q, &sample, 0, 1.0, &[target]).expect("apply")[0];
            prop_assert!((updated - target).abs() <= 1e-10);
        }
    }
}
