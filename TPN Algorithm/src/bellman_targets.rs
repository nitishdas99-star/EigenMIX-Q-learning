use ndarray::Array1;

use crate::core::{Float, TargetBatch, TpnConfig, TpnError, bootstrap_mask};

fn validate_gamma(gamma: Float) -> Result<(), TpnError> {
    if !gamma.is_finite() || !(0.0..=1.0).contains(&gamma) {
        return Err(TpnError::InvalidGamma { gamma });
    }
    Ok(())
}

fn validate_finite_scalar(field: &'static str, value: Float) -> Result<(), TpnError> {
    if !value.is_finite() {
        return Err(TpnError::NonFiniteValue { field, index: 0 });
    }
    Ok(())
}

pub fn compute_q_target_scalar(
    gamma: Float,
    reward: Float,
    done: bool,
    v_next: Float,
) -> Result<Float, TpnError> {
    validate_gamma(gamma)?;
    validate_finite_scalar("reward", reward)?;
    validate_finite_scalar("v_next", v_next)?;

    let out = reward + gamma * bootstrap_mask(done) * v_next;
    validate_finite_scalar("target_q", out)?;
    Ok(out)
}

pub fn compute_v1_target_scalar(
    gamma: Float,
    reward: Float,
    done: bool,
    expected_q_next: Float,
) -> Result<Float, TpnError> {
    validate_gamma(gamma)?;
    validate_finite_scalar("reward", reward)?;
    validate_finite_scalar("expected_q_next", expected_q_next)?;

    let out = reward + gamma * bootstrap_mask(done) * expected_q_next;
    validate_finite_scalar("target_v1", out)?;
    Ok(out)
}

pub fn compute_v2_target_scalar(expected_q_next: Float) -> Result<Float, TpnError> {
    validate_finite_scalar("expected_q_next", expected_q_next)?;
    Ok(expected_q_next)
}

pub fn compute_tpn_targets(
    config: &TpnConfig,
    rewards: &Array1<Float>,
    dones: &[bool],
    v_next: &Array1<Float>,
    expected_q_next: &Array1<Float>,
) -> Result<TargetBatch, TpnError> {
    validate_gamma(config.gamma)?;

    let b = rewards.len();
    if b == 0 {
        return Err(TpnError::EmptyBatch { field: "rewards" });
    }
    if dones.len() != b {
        return Err(TpnError::DimensionMismatch {
            field: "dones",
            expected: vec![b],
            found: vec![dones.len()],
        });
    }
    if v_next.len() != b {
        return Err(TpnError::DimensionMismatch {
            field: "v_next",
            expected: vec![b],
            found: vec![v_next.len()],
        });
    }
    if expected_q_next.len() != b {
        return Err(TpnError::DimensionMismatch {
            field: "expected_q_next",
            expected: vec![b],
            found: vec![expected_q_next.len()],
        });
    }

    let mut target_q = Vec::with_capacity(b);
    let mut target_v1 = Vec::with_capacity(b);
    let mut target_v2 = Vec::with_capacity(b);

    for i in 0..b {
        let tq = compute_q_target_scalar(config.gamma, rewards[i], dones[i], v_next[i])?;
        let tv1 = compute_v1_target_scalar(config.gamma, rewards[i], dones[i], expected_q_next[i])?;
        let tv2 = compute_v2_target_scalar(expected_q_next[i])?;

        if !tq.is_finite() {
            return Err(TpnError::NonFiniteValue {
                field: "target_q",
                index: i,
            });
        }
        if !tv1.is_finite() {
            return Err(TpnError::NonFiniteValue {
                field: "target_v1",
                index: i,
            });
        }
        if !tv2.is_finite() {
            return Err(TpnError::NonFiniteValue {
                field: "target_v2",
                index: i,
            });
        }

        target_q.push(tq);
        target_v1.push(tv1);
        target_v2.push(tv2);
    }

    Ok(TargetBatch {
        target_q: Array1::from(target_q),
        target_v1: Array1::from(target_v1),
        target_v2: Array1::from(target_v2),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use ndarray::array;
    use proptest::prelude::*;

    #[test]
    fn targets_hand_checkable_non_terminal() {
        let config = TpnConfig {
            gamma: 0.9,
            ..TpnConfig::default()
        };
        let rewards = array![1.0, -2.0];
        let dones = vec![false, false];
        let v_next = array![10.0, 5.0];
        let eq_next = array![3.0, -4.0];

        let out = compute_tpn_targets(&config, &rewards, &dones, &v_next, &eq_next)
            .expect("target computation should succeed");

        assert_eq!(out.target_q, array![10.0, 2.5]);
        assert_eq!(out.target_v1, array![3.7, -5.6]);
        assert_eq!(out.target_v2, array![3.0, -4.0]);
    }

    #[test]
    fn terminal_edge_case_no_bootstrap() {
        let config = TpnConfig {
            gamma: 0.75,
            ..TpnConfig::default()
        };
        let rewards = array![2.0];
        let dones = vec![true];
        let v_next = array![100.0];
        let eq_next = array![50.0];

        let out = compute_tpn_targets(&config, &rewards, &dones, &v_next, &eq_next)
            .expect("target computation should succeed");

        assert_eq!(out.target_q, array![2.0]);
        assert_eq!(out.target_v1, array![2.0]);
        assert_eq!(out.target_v2, array![50.0]);
    }

    #[test]
    fn gamma_zero_boundary() {
        let config = TpnConfig {
            gamma: 0.0,
            ..TpnConfig::default()
        };
        let rewards = array![1.5];
        let dones = vec![false];
        let v_next = array![999.0];
        let eq_next = array![123.0];

        let out = compute_tpn_targets(&config, &rewards, &dones, &v_next, &eq_next)
            .expect("target computation should succeed");

        assert_eq!(out.target_q, array![1.5]);
        assert_eq!(out.target_v1, array![1.5]);
        assert_eq!(out.target_v2, array![123.0]);
    }

    #[test]
    fn gamma_one_boundary() {
        let config = TpnConfig {
            gamma: 1.0,
            ..TpnConfig::default()
        };
        let rewards = array![1.0];
        let dones = vec![false];
        let v_next = array![2.0];
        let eq_next = array![3.0];

        let out = compute_tpn_targets(&config, &rewards, &dones, &v_next, &eq_next)
            .expect("target computation should succeed");

        assert_eq!(out.target_q, array![3.0]);
        assert_eq!(out.target_v1, array![4.0]);
        assert_eq!(out.target_v2, array![3.0]);
    }

    #[test]
    fn invalid_gamma_errors() {
        let config = TpnConfig {
            gamma: 1.1,
            ..TpnConfig::default()
        };
        let rewards = array![1.0];
        let dones = vec![false];
        let v_next = array![1.0];
        let eq_next = array![1.0];

        let err = compute_tpn_targets(&config, &rewards, &dones, &v_next, &eq_next)
            .expect_err("invalid gamma should fail");
        assert!(matches!(err, TpnError::InvalidGamma { .. }));
    }

    #[test]
    fn dimension_mismatch_errors() {
        let config = TpnConfig::default();
        let rewards = array![1.0, 2.0];
        let dones = vec![false];
        let v_next = array![1.0, 2.0];
        let eq_next = array![1.0, 2.0];

        let err = compute_tpn_targets(&config, &rewards, &dones, &v_next, &eq_next)
            .expect_err("dimension mismatch should fail");
        assert!(matches!(err, TpnError::DimensionMismatch { .. }));
    }

    #[test]
    fn numeric_stability_extreme_values() {
        let config = TpnConfig {
            gamma: 0.5,
            ..TpnConfig::default()
        };
        let x = Float::MAX / 4.0;
        let rewards = array![x, -x];
        let dones = vec![false, false];
        let v_next = array![x, -x];
        let eq_next = array![x, -x];

        let out = compute_tpn_targets(&config, &rewards, &dones, &v_next, &eq_next)
            .expect("extreme finite values should pass");

        assert!(out.target_q.iter().all(|v| v.is_finite()));
        assert!(out.target_v1.iter().all(|v| v.is_finite()));
        assert!(out.target_v2.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn tolerance_correctness_for_batch_targets() {
        let config = TpnConfig {
            gamma: 0.9,
            ..TpnConfig::default()
        };
        let rewards = array![1.0, 2.0, 3.0];
        let dones = vec![false, true, false];
        let v_next = array![0.1, 10.0, -0.2];
        let eq_next = array![0.5, -9.0, -0.5];

        let out = compute_tpn_targets(&config, &rewards, &dones, &v_next, &eq_next)
            .expect("target computation should succeed");

        let expected_q = [1.09, 2.0, 2.82];
        let expected_v1 = [1.45, 2.0, 2.55];
        let expected_v2 = [0.5, -9.0, -0.5];

        for (actual, expected) in out.target_q.iter().zip(expected_q) {
            assert_abs_diff_eq!(*actual, expected, epsilon = 1e-12);
        }
        for (actual, expected) in out.target_v1.iter().zip(expected_v1) {
            assert_abs_diff_eq!(*actual, expected, epsilon = 1e-12);
        }
        for (actual, expected) in out.target_v2.iter().zip(expected_v2) {
            assert_abs_diff_eq!(*actual, expected, epsilon = 1e-12);
        }
    }

    proptest! {
        #[test]
        fn prop_terminal_transitions_reduce_to_reward(
            reward in -1.0e6f64..1.0e6,
            v_next in -1.0e6f64..1.0e6,
            eq_next in -1.0e6f64..1.0e6,
            gamma in 0.0f64..=1.0f64,
        ) {
            let tq = compute_q_target_scalar(gamma, reward, true, v_next)
                .expect("scalar q target should succeed");
            let tv1 = compute_v1_target_scalar(gamma, reward, true, eq_next)
                .expect("scalar v1 target should succeed");

            prop_assert!((tq - reward).abs() < 1e-12);
            prop_assert!((tv1 - reward).abs() < 1e-12);
        }

        #[test]
        fn prop_gamma_zero_reduces_to_reward(
            reward in -1.0e6f64..1.0e6,
            v_next in -1.0e6f64..1.0e6,
            eq_next in -1.0e6f64..1.0e6,
        ) {
            let tq = compute_q_target_scalar(0.0, reward, false, v_next)
                .expect("gamma=0 q target should succeed");
            let tv1 = compute_v1_target_scalar(0.0, reward, false, eq_next)
                .expect("gamma=0 v1 target should succeed");

            prop_assert!((tq - reward).abs() < 1e-12);
            prop_assert!((tv1 - reward).abs() < 1e-12);
        }

        #[test]
        fn prop_non_terminal_q_difference_matches_bootstrap(
            reward in -1.0e6f64..1.0e6,
            v_next in -1.0e6f64..1.0e6,
            gamma in 0.0f64..=1.0f64,
        ) {
            let tq = compute_q_target_scalar(gamma, reward, false, v_next)
                .expect("non-terminal q target should succeed");
            let baseline = (gamma * v_next).abs().max(reward.abs()).max(1.0);
            let tol = 1e-10 * baseline;
            prop_assert!((tq - reward - gamma * v_next).abs() <= tol);
        }

        #[test]
        fn prop_v2_equals_expected_next_q(
            expected_q_next in -1.0e6f64..1.0e6,
        ) {
            let tv2 = compute_v2_target_scalar(expected_q_next)
                .expect("v2 scalar target should succeed");
            prop_assert!((tv2 - expected_q_next).abs() < 1e-12);
        }
    }
}
