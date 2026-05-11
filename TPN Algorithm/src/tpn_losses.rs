use ndarray::{Array1, Array2};

use crate::core::{Float, LossBatch, PolicyLossMode, TargetBatch, TpnConfig, TpnError};
use crate::policy_value_ops::{compute_expected_q_batch, mae, mean};

fn validate_finite_scalar(field: &'static str, value: Float) -> Result<(), TpnError> {
    if !value.is_finite() {
        return Err(TpnError::NonFiniteValue { field, index: 0 });
    }
    Ok(())
}

fn validate_vector_len(field: &'static str, expected: usize, found: usize) -> Result<(), TpnError> {
    if expected != found {
        return Err(TpnError::DimensionMismatch {
            field,
            expected: vec![expected],
            found: vec![found],
        });
    }
    Ok(())
}

pub fn compute_policy_score_batch(
    pi_current_all: &Array2<Float>,
    q_current_all: &Array2<Float>,
    tolerance: Float,
) -> Result<Array1<Float>, TpnError> {
    compute_expected_q_batch(pi_current_all, q_current_all, tolerance)
}

pub fn compute_policy_loss_scalar(score: Float, mode: PolicyLossMode) -> Result<Float, TpnError> {
    validate_finite_scalar("policy_score", score)?;

    let out = match mode {
        PolicyLossMode::PaperLiteralScore => score,
        PolicyLossMode::MinimizeNegativeScore => -score,
    };

    validate_finite_scalar("policy_loss", out)?;
    Ok(out)
}

pub fn aggregate_tpn_loss(
    loss_q: Float,
    loss_v1: Float,
    loss_v2: Float,
    loss_p: Float,
) -> Result<LossBatch, TpnError> {
    validate_finite_scalar("loss_q", loss_q)?;
    validate_finite_scalar("loss_v1", loss_v1)?;
    validate_finite_scalar("loss_v2", loss_v2)?;
    validate_finite_scalar("loss_p", loss_p)?;

    let loss_v = loss_v1 + loss_v2;
    validate_finite_scalar("loss_v", loss_v)?;

    let loss_total = loss_q + loss_v + loss_p;
    validate_finite_scalar("loss_total", loss_total)?;

    Ok(LossBatch {
        loss_q,
        loss_v1,
        loss_v2,
        loss_v,
        loss_p,
        loss_total,
    })
}

pub fn compute_tpn_losses_from_parts(
    config: &TpnConfig,
    v_current: &Array1<Float>,
    v_next: &Array1<Float>,
    selected_q_current: &Array1<Float>,
    q_current_all: &Array2<Float>,
    pi_current_all: &Array2<Float>,
    targets: &TargetBatch,
) -> Result<LossBatch, TpnError> {
    let b = v_current.len();
    if b == 0 {
        return Err(TpnError::EmptyBatch { field: "v_current" });
    }

    validate_vector_len("v_next", b, v_next.len())?;
    validate_vector_len("selected_q_current", b, selected_q_current.len())?;
    validate_vector_len("target_q", b, targets.target_q.len())?;
    validate_vector_len("target_v1", b, targets.target_v1.len())?;
    validate_vector_len("target_v2", b, targets.target_v2.len())?;

    if q_current_all.nrows() != b {
        return Err(TpnError::DimensionMismatch {
            field: "q_current_all",
            expected: vec![b, q_current_all.ncols()],
            found: vec![q_current_all.nrows(), q_current_all.ncols()],
        });
    }
    if pi_current_all.nrows() != b || pi_current_all.ncols() != q_current_all.ncols() {
        return Err(TpnError::DimensionMismatch {
            field: "pi_current_all",
            expected: vec![b, q_current_all.ncols()],
            found: vec![pi_current_all.nrows(), pi_current_all.ncols()],
        });
    }

    let loss_q = mae(selected_q_current, &targets.target_q)?;
    let loss_v1 = mae(v_current, &targets.target_v1)?;
    let loss_v2 = mae(v_next, &targets.target_v2)?;

    let policy_scores =
        compute_policy_score_batch(pi_current_all, q_current_all, config.policy_sum_tolerance)?;

    let policy_loss_samples = Array1::from_iter(
        policy_scores
            .iter()
            .copied()
            .map(|s| compute_policy_loss_scalar(s, config.policy_loss_mode))
            .collect::<Result<Vec<_>, _>>()?,
    );
    let loss_p = mean(&policy_loss_samples)?;

    aggregate_tpn_loss(loss_q, loss_v1, loss_v2, loss_p)
}

// Backward-compatible wrapper used by existing integration flow.
pub fn compute_loss_batch(
    config: &TpnConfig,
    selected_q_current: &Array1<Float>,
    v_current: &Array1<Float>,
    v_next: &Array1<Float>,
    targets: &TargetBatch,
    policy_scores: &Array1<Float>,
) -> Result<LossBatch, TpnError> {
    let b = selected_q_current.len();
    validate_vector_len("v_current", b, v_current.len())?;
    validate_vector_len("v_next", b, v_next.len())?;
    validate_vector_len("target_q", b, targets.target_q.len())?;
    validate_vector_len("target_v1", b, targets.target_v1.len())?;
    validate_vector_len("target_v2", b, targets.target_v2.len())?;
    validate_vector_len("policy_scores", b, policy_scores.len())?;

    let loss_q = mae(selected_q_current, &targets.target_q)?;
    let loss_v1 = mae(v_current, &targets.target_v1)?;
    let loss_v2 = mae(v_next, &targets.target_v2)?;

    let policy_loss_samples = Array1::from_iter(
        policy_scores
            .iter()
            .copied()
            .map(|s| compute_policy_loss_scalar(s, config.policy_loss_mode))
            .collect::<Result<Vec<_>, _>>()?,
    );
    let loss_p = mean(&policy_loss_samples)?;

    aggregate_tpn_loss(loss_q, loss_v1, loss_v2, loss_p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use ndarray::array;
    use proptest::prelude::*;

    type HandCaseInputs = (
        TpnConfig,
        Array1<Float>,
        Array1<Float>,
        Array1<Float>,
        Array2<Float>,
        Array2<Float>,
        TargetBatch,
    );

    fn hand_case_inputs() -> HandCaseInputs {
        let config = TpnConfig {
            gamma: 0.9,
            policy_sum_tolerance: 1e-9,
            finite_check: true,
            policy_loss_mode: PolicyLossMode::MinimizeNegativeScore,
        };

        let v_current = array![0.2, -0.4];
        let v_next = array![0.3, 0.8];
        let selected_q_current = array![2.0, 1.5];
        let q_current_all = array![[2.0, 1.0, 0.0], [0.5, -0.5, 1.5]];
        let pi_current_all = array![[0.2, 0.5, 0.3], [0.1, 0.2, 0.7]];
        let targets = TargetBatch {
            target_q: array![1.27, -1.0],
            target_v1: array![2.62, -1.0],
            target_v2: array![1.8, 0.0],
        };

        (
            config,
            v_current,
            v_next,
            selected_q_current,
            q_current_all,
            pi_current_all,
            targets,
        )
    }

    #[test]
    fn losses_hand_checkable() {
        let (config, v_current, v_next, selected_q_current, q_current_all, pi_current_all, targets) =
            hand_case_inputs();

        let losses = compute_tpn_losses_from_parts(
            &config,
            &v_current,
            &v_next,
            &selected_q_current,
            &q_current_all,
            &pi_current_all,
            &targets,
        )
        .expect("loss computation should succeed");

        assert_abs_diff_eq!(losses.loss_q, 1.615, epsilon = 1e-12);
        assert_abs_diff_eq!(losses.loss_v1, 1.51, epsilon = 1e-12);
        assert_abs_diff_eq!(losses.loss_v2, 1.15, epsilon = 1e-12);
        assert_abs_diff_eq!(losses.loss_v, 2.66, epsilon = 1e-12);
        assert_abs_diff_eq!(losses.loss_p, -0.95, epsilon = 1e-12);
        assert_abs_diff_eq!(losses.loss_total, 3.325, epsilon = 1e-12);
    }

    #[test]
    fn zero_residual_edge_case() {
        let config = TpnConfig {
            policy_loss_mode: PolicyLossMode::PaperLiteralScore,
            ..TpnConfig::default()
        };

        let v_current = array![1.0];
        let v_next = array![2.0];
        let selected_q_current = array![3.0];
        let q_current_all = array![[4.0]];
        let pi_current_all = array![[1.0]];
        let targets = TargetBatch {
            target_q: array![3.0],
            target_v1: array![1.0],
            target_v2: array![2.0],
        };

        let losses = compute_tpn_losses_from_parts(
            &config,
            &v_current,
            &v_next,
            &selected_q_current,
            &q_current_all,
            &pi_current_all,
            &targets,
        )
        .expect("loss computation should succeed");

        assert_abs_diff_eq!(losses.loss_q, 0.0, epsilon = 1e-12);
        assert_abs_diff_eq!(losses.loss_v1, 0.0, epsilon = 1e-12);
        assert_abs_diff_eq!(losses.loss_v2, 0.0, epsilon = 1e-12);
        assert_abs_diff_eq!(losses.loss_v, 0.0, epsilon = 1e-12);
        assert_abs_diff_eq!(losses.loss_p, 4.0, epsilon = 1e-12);
        assert_abs_diff_eq!(losses.loss_total, 4.0, epsilon = 1e-12);
    }

    #[test]
    fn policy_loss_sign_modes_boundary() {
        let score = 2.5;
        let literal = compute_policy_loss_scalar(score, PolicyLossMode::PaperLiteralScore)
            .expect("paper-literal mode should succeed");
        let minimize = compute_policy_loss_scalar(score, PolicyLossMode::MinimizeNegativeScore)
            .expect("minimize mode should succeed");

        assert_abs_diff_eq!(literal, 2.5, epsilon = 1e-12);
        assert_abs_diff_eq!(minimize, -2.5, epsilon = 1e-12);
    }

    #[test]
    fn invalid_policy_errors() {
        let config = TpnConfig::default();
        let v_current = array![0.0];
        let v_next = array![0.0];
        let selected_q_current = array![0.0];
        let q_current_all = array![[1.0, 2.0]];
        let pi_current_all = array![[1.2, -0.2]];
        let targets = TargetBatch {
            target_q: array![0.0],
            target_v1: array![0.0],
            target_v2: array![0.0],
        };

        let err = compute_tpn_losses_from_parts(
            &config,
            &v_current,
            &v_next,
            &selected_q_current,
            &q_current_all,
            &pi_current_all,
            &targets,
        )
        .expect_err("invalid policy should fail");

        assert!(matches!(err, TpnError::InvalidPolicyProbability { .. }));
    }

    #[test]
    fn dimension_mismatch_errors() {
        let config = TpnConfig::default();
        let v_current = array![0.0, 1.0];
        let v_next = array![0.0];
        let selected_q_current = array![0.0, 1.0];
        let q_current_all = array![[1.0, 2.0], [3.0, 4.0]];
        let pi_current_all = array![[0.5, 0.5], [0.5, 0.5]];
        let targets = TargetBatch {
            target_q: array![0.0, 1.0],
            target_v1: array![0.0, 1.0],
            target_v2: array![0.0, 1.0],
        };

        let err = compute_tpn_losses_from_parts(
            &config,
            &v_current,
            &v_next,
            &selected_q_current,
            &q_current_all,
            &pi_current_all,
            &targets,
        )
        .expect_err("dimension mismatch should fail");

        assert!(matches!(err, TpnError::DimensionMismatch { .. }));
    }

    #[test]
    fn numeric_stability_extreme_residual() {
        let config = TpnConfig {
            policy_loss_mode: PolicyLossMode::PaperLiteralScore,
            ..TpnConfig::default()
        };
        let x = Float::MAX / 8.0;

        let v_current = array![x];
        let v_next = array![-x];
        let selected_q_current = array![x];
        let q_current_all = array![[x, x]];
        let pi_current_all = array![[0.5, 0.5]];
        let targets = TargetBatch {
            target_q: array![x - 1.0],
            target_v1: array![x - 1.0],
            target_v2: array![-x + 1.0],
        };

        let losses = compute_tpn_losses_from_parts(
            &config,
            &v_current,
            &v_next,
            &selected_q_current,
            &q_current_all,
            &pi_current_all,
            &targets,
        )
        .expect("extreme finite values should pass");

        assert!(losses.loss_q.is_finite());
        assert!(losses.loss_v1.is_finite());
        assert!(losses.loss_v2.is_finite());
        assert!(losses.loss_v.is_finite());
        assert!(losses.loss_p.is_finite());
        assert!(losses.loss_total.is_finite());
    }

    #[test]
    fn tolerance_correctness_for_fractional_losses() {
        let config = TpnConfig {
            policy_loss_mode: PolicyLossMode::MinimizeNegativeScore,
            ..TpnConfig::default()
        };
        let v_current = array![0.0, 0.0];
        let v_next = array![0.0, 0.0];
        let selected_q_current = array![0.25, -0.25];
        let q_current_all = array![[0.5, 0.0], [0.0, 0.5]];
        let pi_current_all = array![[0.5, 0.5], [0.25, 0.75]];
        let targets = TargetBatch {
            target_q: array![0.0, 0.0],
            target_v1: array![0.5, -0.5],
            target_v2: array![-0.5, 0.5],
        };

        let losses = compute_tpn_losses_from_parts(
            &config,
            &v_current,
            &v_next,
            &selected_q_current,
            &q_current_all,
            &pi_current_all,
            &targets,
        )
        .expect("loss computation should succeed");

        assert_abs_diff_eq!(losses.loss_q, 0.25, epsilon = 1e-12);
        assert_abs_diff_eq!(losses.loss_v1, 0.5, epsilon = 1e-12);
        assert_abs_diff_eq!(losses.loss_v2, 0.5, epsilon = 1e-12);
        assert_abs_diff_eq!(losses.loss_v, 1.0, epsilon = 1e-12);
    }

    #[test]
    fn total_loss_aggregation_hand_checkable() {
        let out = aggregate_tpn_loss(1.0, 2.0, 3.0, -4.0).expect("aggregation should succeed");
        assert_abs_diff_eq!(out.loss_q, 1.0, epsilon = 1e-12);
        assert_abs_diff_eq!(out.loss_v1, 2.0, epsilon = 1e-12);
        assert_abs_diff_eq!(out.loss_v2, 3.0, epsilon = 1e-12);
        assert_abs_diff_eq!(out.loss_v, 5.0, epsilon = 1e-12);
        assert_abs_diff_eq!(out.loss_p, -4.0, epsilon = 1e-12);
        assert_abs_diff_eq!(out.loss_total, 2.0, epsilon = 1e-12);
    }

    proptest! {
        #[test]
        fn prop_losses_are_non_negative(
            q in -1.0e3f64..1.0e3,
            tq in -1.0e3f64..1.0e3,
            v in -1.0e3f64..1.0e3,
            tv1 in -1.0e3f64..1.0e3,
            vn in -1.0e3f64..1.0e3,
            tv2 in -1.0e3f64..1.0e3,
        ) {
            let loss_q = mae(&array![q], &array![tq]).expect("mae should succeed");
            let loss_v1 = mae(&array![v], &array![tv1]).expect("mae should succeed");
            let loss_v2 = mae(&array![vn], &array![tv2]).expect("mae should succeed");

            prop_assert!(loss_q >= 0.0);
            prop_assert!(loss_v1 >= 0.0);
            prop_assert!(loss_v2 >= 0.0);
        }

        #[test]
        fn prop_loss_composition_holds(
            loss_q in 0.0f64..1.0e6,
            loss_v1 in 0.0f64..1.0e6,
            loss_v2 in 0.0f64..1.0e6,
            loss_p in -1.0e6f64..1.0e6,
        ) {
            let out = aggregate_tpn_loss(loss_q, loss_v1, loss_v2, loss_p)
                .expect("aggregation should succeed");

            prop_assert!((out.loss_v - (loss_v1 + loss_v2)).abs() <= 1e-8 * (out.loss_v.abs().max(1.0)));
            prop_assert!((out.loss_total - (loss_q + out.loss_v + loss_p)).abs() <= 1e-8 * (out.loss_total.abs().max(1.0)));
        }

        #[test]
        fn prop_policy_loss_mode_semantics(
            q0 in -1.0e3f64..1.0e3,
            q1 in -1.0e3f64..1.0e3,
            p in 0.0f64..=1.0f64,
        ) {
            let pi = array![[p, 1.0 - p]];
            let q = array![[q0, q1]];
            let score = compute_policy_score_batch(&pi, &q, 1e-9)
                .expect("policy score should succeed")[0];

            let paper = compute_policy_loss_scalar(score, PolicyLossMode::PaperLiteralScore)
                .expect("paper mode should succeed");
            let min = compute_policy_loss_scalar(score, PolicyLossMode::MinimizeNegativeScore)
                .expect("minimize mode should succeed");

            prop_assert!((paper - score).abs() < 1e-10 * score.abs().max(1.0));
            prop_assert!((min + score).abs() < 1e-10 * score.abs().max(1.0));
        }
    }
}
