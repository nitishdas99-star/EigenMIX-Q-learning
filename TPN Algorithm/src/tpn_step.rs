use crate::bellman_targets::compute_tpn_targets;
use crate::core::{
    PredictionBatch, TpnConfig, TpnError, TpnStepOutput, TransitionBatch, validate_actions,
    validate_config, validate_finite_array1, validate_finite_array2, validate_policy_rows,
    validate_prediction_batch, validate_transition_batch,
};
use crate::policy_value_ops::{compute_expected_q_batch, gather_selected_q};
use crate::tpn_losses::compute_tpn_losses_from_parts;

pub fn validate_step_inputs(
    config: &TpnConfig,
    transitions: &TransitionBatch,
    predictions: &PredictionBatch,
) -> Result<(usize, usize, usize), TpnError> {
    validate_config(config)?;

    let (b, d) = validate_transition_batch(transitions)?;
    let (pb, pd, a) = validate_prediction_batch(transitions, predictions)?;

    if b != pb || d != pd {
        return Err(TpnError::DimensionMismatch {
            field: "step_inputs",
            expected: vec![b, d],
            found: vec![pb, pd],
        });
    }

    validate_actions(&transitions.actions, a)?;
    validate_policy_rows(&predictions.pi_current_all, config.policy_sum_tolerance)?;
    validate_policy_rows(&predictions.pi_next_all, config.policy_sum_tolerance)?;

    if config.finite_check {
        validate_finite_array2(&transitions.states, "states")?;
        validate_finite_array1(&transitions.rewards, "rewards")?;
        validate_finite_array2(&transitions.next_states, "next_states")?;

        validate_finite_array1(&predictions.v_current, "v_current")?;
        validate_finite_array1(&predictions.v_next, "v_next")?;
        validate_finite_array2(&predictions.q_current_all, "q_current_all")?;
        validate_finite_array2(&predictions.q_next_all, "q_next_all")?;
        validate_finite_array2(&predictions.pi_current_all, "pi_current_all")?;
        validate_finite_array2(&predictions.pi_next_all, "pi_next_all")?;
    }

    Ok((b, d, a))
}

pub fn compute_tpn_step(
    config: &TpnConfig,
    transitions: &TransitionBatch,
    predictions: &PredictionBatch,
) -> Result<TpnStepOutput, TpnError> {
    let _ = validate_step_inputs(config, transitions, predictions)?;

    let expected_q_current = compute_expected_q_batch(
        &predictions.pi_current_all,
        &predictions.q_current_all,
        config.policy_sum_tolerance,
    )?;
    let expected_q_next = compute_expected_q_batch(
        &predictions.pi_next_all,
        &predictions.q_next_all,
        config.policy_sum_tolerance,
    )?;
    let selected_q_current = gather_selected_q(&predictions.q_current_all, &transitions.actions)?;

    let targets = compute_tpn_targets(
        config,
        &transitions.rewards,
        &transitions.dones,
        &predictions.v_next,
        &expected_q_next,
    )?;

    let losses = compute_tpn_losses_from_parts(
        config,
        &predictions.v_current,
        &predictions.v_next,
        &selected_q_current,
        &predictions.q_current_all,
        &predictions.pi_current_all,
        &targets,
    )?;

    Ok(TpnStepOutput {
        expected_q_current,
        expected_q_next,
        selected_q_current,
        targets,
        losses,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{Float, PolicyLossMode};
    use approx::assert_abs_diff_eq;
    use ndarray::{Array1, Array2, array};
    use proptest::prelude::*;

    fn golden_case() -> (TpnConfig, TransitionBatch, PredictionBatch) {
        let config = TpnConfig {
            gamma: 0.9,
            policy_loss_mode: PolicyLossMode::MinimizeNegativeScore,
            ..TpnConfig::default()
        };

        let transitions = TransitionBatch {
            states: array![[1.0, 2.0], [3.0, 4.0]],
            actions: vec![0, 2],
            rewards: array![1.0, -1.0],
            next_states: array![[1.5, 2.5], [3.5, 4.5]],
            dones: vec![false, true],
        };

        let predictions = PredictionBatch {
            v_current: array![0.2, -0.4],
            v_next: array![0.3, 0.8],
            q_current_all: array![[2.0, 1.0, 0.0], [0.5, -0.5, 1.5]],
            q_next_all: array![[1.0, 2.0, 3.0], [-1.0, 1.0, 0.0]],
            pi_current_all: array![[0.2, 0.5, 0.3], [0.1, 0.2, 0.7]],
            pi_next_all: array![[0.4, 0.4, 0.2], [0.3, 0.3, 0.4]],
        };

        (config, transitions, predictions)
    }

    fn build_valid_case(b: usize) -> (TpnConfig, TransitionBatch, PredictionBatch) {
        let d = 2usize;
        let a = 3usize;

        let config = TpnConfig {
            gamma: 0.95,
            policy_loss_mode: PolicyLossMode::PaperLiteralScore,
            ..TpnConfig::default()
        };

        let transitions = TransitionBatch {
            states: Array2::from_shape_fn((b, d), |(i, j)| (i * (j + 1)) as Float * 0.1),
            actions: (0..b).map(|i| i % a).collect(),
            rewards: Array1::from_iter((0..b).map(|i| i as Float * 0.01 - 0.5)),
            next_states: Array2::from_shape_fn((b, d), |(i, j)| (i * (j + 2)) as Float * 0.1),
            dones: (0..b).map(|i| i % 2 == 0).collect(),
        };

        let predictions = PredictionBatch {
            v_current: Array1::from_iter((0..b).map(|i| (i % 7) as Float * 0.1)),
            v_next: Array1::from_iter((0..b).map(|i| (i % 5) as Float * 0.2)),
            q_current_all: Array2::from_shape_fn((b, a), |(i, j)| (i + j) as Float * 0.05),
            q_next_all: Array2::from_shape_fn((b, a), |(i, j)| (i * 2 + j) as Float * 0.03),
            pi_current_all: Array2::from_shape_fn((b, a), |(_, j)| [0.2, 0.3, 0.5][j]),
            pi_next_all: Array2::from_shape_fn((b, a), |(_, j)| [0.4, 0.4, 0.2][j]),
        };

        (config, transitions, predictions)
    }

    #[test]
    fn tpn_step_hand_checkable_golden() {
        let (config, transitions, predictions) = golden_case();
        let out =
            compute_tpn_step(&config, &transitions, &predictions).expect("tpn step should succeed");

        for (actual, expected) in out.expected_q_current.iter().zip([0.9, 1.0]) {
            assert!((*actual - expected).abs() < 1e-12);
        }
        for (actual, expected) in out.expected_q_next.iter().zip([1.8, 0.0]) {
            assert!((*actual - expected).abs() < 1e-12);
        }
        for (actual, expected) in out.selected_q_current.iter().zip([2.0, 1.5]) {
            assert!((*actual - expected).abs() < 1e-12);
        }
        assert!((out.losses.loss_total - 3.325).abs() < 1e-12);
    }

    #[test]
    fn minimum_size_edge_case() {
        let config = TpnConfig {
            gamma: 0.0,
            ..TpnConfig::default()
        };
        let transitions = TransitionBatch {
            states: array![[0.0]],
            actions: vec![0],
            rewards: array![2.0],
            next_states: array![[1.0]],
            dones: vec![false],
        };
        let predictions = PredictionBatch {
            v_current: array![0.1],
            v_next: array![0.2],
            q_current_all: array![[3.0]],
            q_next_all: array![[4.0]],
            pi_current_all: array![[1.0]],
            pi_next_all: array![[1.0]],
        };

        let out = compute_tpn_step(&config, &transitions, &predictions)
            .expect("edge case should succeed");
        assert_eq!(out.expected_q_current, array![3.0]);
        assert_eq!(out.expected_q_next, array![4.0]);
        assert_eq!(out.selected_q_current, array![3.0]);
        assert_eq!(out.targets.target_q, array![2.0]);
    }

    #[test]
    fn terminal_boundary_no_bootstrap() {
        let (config, mut transitions, predictions) = golden_case();
        transitions.dones = vec![true, true];

        let out = compute_tpn_step(&config, &transitions, &predictions)
            .expect("terminal boundary case should succeed");

        for (tq, r) in out.targets.target_q.iter().zip(transitions.rewards.iter()) {
            assert_abs_diff_eq!(*tq, *r, epsilon = 1e-12);
        }
        for (tv1, r) in out.targets.target_v1.iter().zip(transitions.rewards.iter()) {
            assert_abs_diff_eq!(*tv1, *r, epsilon = 1e-12);
        }
    }

    #[test]
    fn invalid_prediction_policy_errors() {
        let (config, transitions, mut predictions) = golden_case();
        predictions.pi_current_all = array![[0.9, 0.9, -0.8], [0.1, 0.2, 0.7]];

        let err = compute_tpn_step(&config, &transitions, &predictions)
            .expect_err("invalid policy should fail");

        assert!(matches!(err, TpnError::InvalidPolicyProbability { .. }));
    }

    #[test]
    fn dimension_mismatch_errors() {
        let (config, transitions, mut predictions) = golden_case();
        predictions.q_next_all = array![[1.0, 2.0], [3.0, 4.0]];

        let err = compute_tpn_step(&config, &transitions, &predictions)
            .expect_err("dimension mismatch should fail");

        assert!(matches!(err, TpnError::DimensionMismatch { .. }));
    }

    #[test]
    fn numeric_stability_extreme_but_finite() {
        let x = Float::MAX / 16.0;
        let config = TpnConfig {
            gamma: 0.5,
            policy_loss_mode: PolicyLossMode::MinimizeNegativeScore,
            ..TpnConfig::default()
        };
        let transitions = TransitionBatch {
            states: array![[x, x], [-x, -x]],
            actions: vec![0, 1],
            rewards: array![x, -x],
            next_states: array![[x, x], [-x, -x]],
            dones: vec![false, false],
        };
        let predictions = PredictionBatch {
            v_current: array![x, -x],
            v_next: array![x, -x],
            q_current_all: array![[x, x, x], [-x, -x, -x]],
            q_next_all: array![[x, x, x], [-x, -x, -x]],
            pi_current_all: array![[0.2, 0.3, 0.5], [0.2, 0.3, 0.5]],
            pi_next_all: array![[0.4, 0.4, 0.2], [0.4, 0.4, 0.2]],
        };

        let out = compute_tpn_step(&config, &transitions, &predictions)
            .expect("extreme finite values should succeed");

        assert!(out.losses.loss_total.is_finite());
        assert!(out.targets.target_q.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn tolerance_correctness_full_step() {
        let (mut config, transitions, mut predictions) = golden_case();
        config.policy_sum_tolerance = 1e-8;

        predictions.pi_current_all = array![[0.2, 0.5, 0.3 + 5e-9], [0.1, 0.2, 0.7]];
        assert!(compute_tpn_step(&config, &transitions, &predictions).is_ok());

        predictions.pi_current_all = array![[0.2, 0.5, 0.3 + 2e-7], [0.1, 0.2, 0.7]];
        let err = compute_tpn_step(&config, &transitions, &predictions)
            .expect_err("policy row sum beyond tolerance should fail");
        assert!(matches!(err, TpnError::InvalidPolicyRowSum { .. }));
    }

    #[test]
    fn pure_function_determinism() {
        let (config, transitions, predictions) = golden_case();
        let a = compute_tpn_step(&config, &transitions, &predictions)
            .expect("first call should succeed");
        let b = compute_tpn_step(&config, &transitions, &predictions)
            .expect("second call should succeed");

        assert_eq!(a, b);
    }

    proptest! {
        #[test]
        fn prop_target_v2_equals_expected_q_next(b in 1usize..20) {
            let (config, transitions, predictions) = build_valid_case(b);
            let out = compute_tpn_step(&config, &transitions, &predictions)
                .expect("step should succeed");

            for (tv2, eqn) in out.targets.target_v2.iter().zip(out.expected_q_next.iter()) {
                prop_assert!((*tv2 - *eqn).abs() <= 1e-12);
            }
        }

        #[test]
        fn prop_terminal_samples_have_reward_targets(
            reward in -1.0e6f64..1.0e6,
            gamma in 0.0f64..=1.0f64,
            v_next in -1.0e6f64..1.0e6,
            eq_next in -1.0e6f64..1.0e6,
        ) {
            let config = TpnConfig { gamma, ..TpnConfig::default() };
            let transitions = TransitionBatch {
                states: array![[0.0]],
                actions: vec![0],
                rewards: array![reward],
                next_states: array![[1.0]],
                dones: vec![true],
            };
            let predictions = PredictionBatch {
                v_current: array![0.0],
                v_next: array![v_next],
                q_current_all: array![[0.0]],
                q_next_all: array![[eq_next]],
                pi_current_all: array![[1.0]],
                pi_next_all: array![[1.0]],
            };

            let out = compute_tpn_step(&config, &transitions, &predictions)
                .expect("step should succeed");

            prop_assert!((out.targets.target_q[0] - reward).abs() <= 1e-12);
            prop_assert!((out.targets.target_v1[0] - reward).abs() <= 1e-12);
        }

        #[test]
        fn prop_intermediate_lengths_match_batch_size(b in 1usize..64) {
            let (config, transitions, predictions) = build_valid_case(b);
            let out = compute_tpn_step(&config, &transitions, &predictions)
                .expect("step should succeed");

            prop_assert_eq!(out.expected_q_current.len(), b);
            prop_assert_eq!(out.expected_q_next.len(), b);
            prop_assert_eq!(out.selected_q_current.len(), b);
            prop_assert_eq!(out.targets.target_q.len(), b);
            prop_assert_eq!(out.targets.target_v1.len(), b);
            prop_assert_eq!(out.targets.target_v2.len(), b);
        }

        #[test]
        fn prop_total_loss_composition(b in 1usize..32) {
            let (config, transitions, predictions) = build_valid_case(b);
            let out = compute_tpn_step(&config, &transitions, &predictions)
                .expect("step should succeed");

            let rhs = out.losses.loss_q + out.losses.loss_v1 + out.losses.loss_v2 + out.losses.loss_p;
            prop_assert!((out.losses.loss_total - rhs).abs() <= 1e-9 * rhs.abs().max(1.0));
        }

        #[test]
        fn prop_expected_q_within_row_min_max(
            q0 in -1.0e3f64..1.0e3,
            q1 in -1.0e3f64..1.0e3,
            p in 0.0f64..=1.0f64,
        ) {
            let config = TpnConfig::default();
            let transitions = TransitionBatch {
                states: array![[0.0]],
                actions: vec![0],
                rewards: array![0.0],
                next_states: array![[1.0]],
                dones: vec![false],
            };
            let predictions = PredictionBatch {
                v_current: array![0.0],
                v_next: array![0.0],
                q_current_all: array![[q0, q1]],
                q_next_all: array![[q0, q1]],
                pi_current_all: array![[p, 1.0 - p]],
                pi_next_all: array![[p, 1.0 - p]],
            };

            let out = compute_tpn_step(&config, &transitions, &predictions)
                .expect("step should succeed");

            let lo = q0.min(q1);
            let hi = q0.max(q1);
            let eq = out.expected_q_current[0];
            prop_assert!(eq >= lo - 1e-10 && eq <= hi + 1e-10);
        }
    }
}
