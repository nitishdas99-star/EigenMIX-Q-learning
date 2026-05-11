use ndarray::{Array1, Array2};

use crate::core::{Float, TpnError, validate_policy_rows};

pub fn compute_expected_q_batch(
    policy: &Array2<Float>,
    q_values: &Array2<Float>,
    tolerance: Float,
) -> Result<Array1<Float>, TpnError> {
    validate_policy_rows(policy, tolerance)?;

    if policy.dim() != q_values.dim() {
        return Err(TpnError::DimensionMismatch {
            field: "policy/q_values",
            expected: vec![policy.nrows(), policy.ncols()],
            found: vec![q_values.nrows(), q_values.ncols()],
        });
    }

    let b = policy.nrows();
    let a = policy.ncols();

    for ((row, col), value) in q_values.indexed_iter() {
        if !value.is_finite() {
            return Err(TpnError::NonFiniteValue {
                field: "q_values",
                index: row * a + col,
            });
        }
    }

    let expected = Array1::from_iter((0..b).map(|i| {
        policy
            .row(i)
            .iter()
            .zip(q_values.row(i).iter())
            .map(|(p, q)| p * q)
            .sum::<Float>()
    }));

    Ok(expected)
}

pub fn gather_selected_q(
    q_values: &Array2<Float>,
    actions: &[usize],
) -> Result<Array1<Float>, TpnError> {
    let b = q_values.nrows();
    let a = q_values.ncols();

    if b == 0 {
        return Err(TpnError::EmptyBatch { field: "q_values" });
    }
    if a == 0 {
        return Err(TpnError::EmptyActionSpace { field: "q_values" });
    }
    if actions.len() != b {
        return Err(TpnError::DimensionMismatch {
            field: "actions",
            expected: vec![b],
            found: vec![actions.len()],
        });
    }

    let mut selected = Vec::with_capacity(b);
    for (i, &action) in actions.iter().enumerate() {
        if action >= a {
            return Err(TpnError::InvalidActionIndex {
                index: i,
                action,
                action_count: a,
            });
        }
        let value = q_values[(i, action)];
        if !value.is_finite() {
            return Err(TpnError::NonFiniteValue {
                field: "q_values",
                index: i * a + action,
            });
        }
        selected.push(value);
    }

    Ok(Array1::from(selected))
}

pub fn mean(values: &Array1<Float>) -> Result<Float, TpnError> {
    if values.is_empty() {
        return Err(TpnError::EmptyBatch { field: "values" });
    }

    let mut sum = 0.0;
    for (i, &v) in values.iter().enumerate() {
        if !v.is_finite() {
            return Err(TpnError::NonFiniteValue {
                field: "values",
                index: i,
            });
        }
        sum += v;
    }

    Ok(sum / values.len() as Float)
}

pub fn mae(predicted: &Array1<Float>, target: &Array1<Float>) -> Result<Float, TpnError> {
    if predicted.len() != target.len() {
        return Err(TpnError::DimensionMismatch {
            field: "predicted/target",
            expected: vec![predicted.len()],
            found: vec![target.len()],
        });
    }
    if predicted.is_empty() {
        return Err(TpnError::EmptyBatch {
            field: "predicted/target",
        });
    }

    let mut sum_abs = 0.0;
    for (i, (&p, &t)) in predicted.iter().zip(target.iter()).enumerate() {
        if !p.is_finite() {
            return Err(TpnError::NonFiniteValue {
                field: "predicted",
                index: i,
            });
        }
        if !t.is_finite() {
            return Err(TpnError::NonFiniteValue {
                field: "target",
                index: i,
            });
        }
        sum_abs += (p - t).abs();
    }

    Ok(sum_abs / predicted.len() as Float)
}

// Backward-compatible wrappers.
pub fn compute_expected_q(
    policy: &Array2<Float>,
    q_values: &Array2<Float>,
) -> Result<Array1<Float>, TpnError> {
    compute_expected_q_batch(policy, q_values, crate::core::DEFAULT_POLICY_SUM_TOLERANCE)
}

pub fn compute_selected_q(
    q_values: &Array2<Float>,
    actions: &[usize],
) -> Result<Array1<Float>, TpnError> {
    gather_selected_q(q_values, actions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use ndarray::array;
    use proptest::prelude::*;

    #[test]
    fn expected_q_hand_checkable() {
        let pi = array![[0.5, 0.5], [0.25, 0.75]];
        let q = array![[2.0, 4.0], [1.0, 5.0]];

        let out = compute_expected_q_batch(&pi, &q, 1e-9).expect("expected q should succeed");
        assert_eq!(out, array![3.0, 4.0]);
    }

    #[test]
    fn single_action_edge_case() {
        let pi = array![[1.0], [1.0]];
        let q = array![[2.5], [-3.0]];
        let out = compute_expected_q_batch(&pi, &q, 1e-9).expect("single-action should pass");
        assert_eq!(out, array![2.5, -3.0]);
    }

    #[test]
    fn deterministic_policy_boundary() {
        let pi = array![[1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
        let q = array![[10.0, -2.0, 3.0], [7.0, 8.0, 9.0]];
        let out = compute_expected_q_batch(&pi, &q, 1e-9).expect("one-hot policy should pass");
        assert_eq!(out, array![10.0, 9.0]);
    }

    #[test]
    fn invalid_policy_probability_errors() {
        let pi = array![[1.2, -0.2]];
        let q = array![[1.0, 2.0]];
        let err = compute_expected_q_batch(&pi, &q, 1e-9).expect_err("invalid policy must fail");
        assert!(matches!(err, TpnError::InvalidPolicyProbability { .. }));
    }

    #[test]
    fn dimension_mismatch_errors() {
        let pi = array![[0.5, 0.5]];
        let q = array![[1.0, 2.0, 3.0]];
        let err = compute_expected_q_batch(&pi, &q, 1e-9).expect_err("shape mismatch must fail");
        assert!(matches!(err, TpnError::DimensionMismatch { .. }));
    }

    #[test]
    fn numeric_stability_extreme_dot_product() {
        let x = Float::MAX / 8.0;
        let pi = array![[0.5, 0.5]];
        let q = array![[x, x]];
        let out = compute_expected_q_batch(&pi, &q, 1e-9).expect("finite dot should pass");
        assert!(out[0].is_finite());
        assert_abs_diff_eq!(out[0], x, epsilon = x * 1e-12);
    }

    #[test]
    fn policy_row_sum_tolerance_correctness() {
        let tol = 1e-9;
        let pi_ok = array![[0.5, 0.5 + tol * 0.5]];
        let pi_bad = array![[0.5, 0.5 + tol * 2.0]];
        let q = array![[1.0, 2.0]];

        assert!(compute_expected_q_batch(&pi_ok, &q, tol).is_ok());
        let err = compute_expected_q_batch(&pi_bad, &q, tol)
            .expect_err("policy sum beyond tolerance must fail");
        assert!(matches!(err, TpnError::InvalidPolicyRowSum { .. }));
    }

    #[test]
    fn gather_selected_q_hand_checkable() {
        let q = array![[2.0, 4.0], [1.0, 5.0], [9.0, 8.0]];
        let actions = vec![1, 0, 1];
        let selected = gather_selected_q(&q, &actions).expect("gather should pass");
        assert_eq!(selected, array![4.0, 1.0, 8.0]);
    }

    #[test]
    fn mae_hand_checkable() {
        let p = array![1.0, 3.0, -1.0];
        let t = array![2.0, 1.0, -1.0];
        let v = mae(&p, &t).expect("mae should pass");
        assert_abs_diff_eq!(v, 1.0, epsilon = 1e-12);
    }

    proptest! {
        #[test]
        fn prop_one_hot_policy_matches_selected_q(
            q0 in -1000.0f64..1000.0,
            q1 in -1000.0f64..1000.0,
            pick_first in any::<bool>(),
        ) {
            let pi = if pick_first {
                array![[1.0, 0.0]]
            } else {
                array![[0.0, 1.0]]
            };
            let q = array![[q0, q1]];
            let expected = compute_expected_q_batch(&pi, &q, 1e-9).expect("one-hot policy should pass");
            let chosen = if pick_first { q0 } else { q1 };
            prop_assert!((expected[0] - chosen).abs() < 1e-10);
        }

        #[test]
        fn prop_uniform_q_row_returns_same_constant(
            c in -1.0e6f64..1.0e6,
            p in 0.0f64..=1.0f64,
        ) {
            let pi = array![[p, 1.0 - p]];
            let q = array![[c, c]];
            let expected = compute_expected_q_batch(&pi, &q, 1e-9).expect("constant q row should pass");
            let tol = 1e-10 * c.abs().max(1.0);
            prop_assert!((expected[0] - c).abs() <= tol);
        }

        #[test]
        fn prop_expected_q_within_row_min_max(
            q0 in -1000.0f64..1000.0,
            q1 in -1000.0f64..1000.0,
            p in 0.0f64..=1.0f64,
        ) {
            let pi = array![[p, 1.0 - p]];
            let q = array![[q0, q1]];
            let expected = compute_expected_q_batch(&pi, &q, 1e-9).expect("valid policy should pass");
            let lo = q0.min(q1);
            let hi = q0.max(q1);
            prop_assert!(expected[0] >= lo - 1e-10 && expected[0] <= hi + 1e-10);
        }

        #[test]
        fn prop_mae_non_negative_and_zero_for_equal_vectors(
            v0 in -1000.0f64..1000.0,
            v1 in -1000.0f64..1000.0,
        ) {
            let x = array![v0, v1];
            let y = array![v0, v1];

            let zero = mae(&x, &y).expect("mae on equal vectors should pass");
            prop_assert!(zero.abs() < 1e-12);

            let y2 = array![v0 + 1.0, v1 - 2.0];
            let m = mae(&x, &y2).expect("mae should pass");
            prop_assert!(m >= 0.0);
        }
    }
}
