use crate::core::{
    EacError, QPairBatch, Scalar, validate_discount, validate_finite_slice, validate_nonnegative,
    validate_probability,
};
use crate::q_stats::{q_pair_stats, validate_q_pair};

#[derive(Debug, Clone, PartialEq)]
pub struct TargetBatch {
    pub y: Vec<Scalar>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CriticLosses {
    pub loss_q1: Scalar,
    pub loss_q2: Scalar,
}

pub fn td3_targets(
    rewards: &[Scalar],
    masks: &[Scalar],
    gamma: Scalar,
    target_qs: &QPairBatch,
) -> Result<TargetBatch, EacError> {
    validate_discount(gamma)?;
    let batch = validate_q_pair(target_qs)?;
    validate_rewards_and_masks(rewards, masks, batch)?;

    let stats = q_pair_stats(target_qs)?;
    let mut y = Vec::with_capacity(batch);

    for idx in 0..batch {
        let target = rewards[idx] + masks[idx] * gamma * stats.mins[idx];
        ensure_finite("td3_target", idx, target)?;
        y.push(target);
    }

    Ok(TargetBatch { y })
}

pub fn sac_targets(
    rewards: &[Scalar],
    masks: &[Scalar],
    gamma: Scalar,
    alpha: Scalar,
    target_qs: &QPairBatch,
    next_logp: &[Scalar],
) -> Result<TargetBatch, EacError> {
    validate_discount(gamma)?;
    validate_nonnegative("alpha", alpha)?;

    let batch = validate_q_pair(target_qs)?;
    validate_rewards_and_masks(rewards, masks, batch)?;

    if next_logp.len() != batch {
        return Err(EacError::LengthMismatch {
            name: "next_logp",
            expected: batch,
            actual: next_logp.len(),
        });
    }
    validate_finite_slice("next_logp", next_logp)?;

    let stats = q_pair_stats(target_qs)?;
    let mut y = Vec::with_capacity(batch);

    for idx in 0..batch {
        let entropy_adjusted = stats.mins[idx] - alpha * next_logp[idx];
        ensure_finite("sac_entropy_adjusted", idx, entropy_adjusted)?;

        let target = rewards[idx] + masks[idx] * gamma * entropy_adjusted;
        ensure_finite("sac_target", idx, target)?;
        y.push(target);
    }

    Ok(TargetBatch { y })
}

pub fn mse_loss(predicted: &[Scalar], target: &[Scalar]) -> Result<Scalar, EacError> {
    if predicted.is_empty() {
        return Err(EacError::EmptyBatch);
    }

    if predicted.len() != target.len() {
        return Err(EacError::LengthMismatch {
            name: "target",
            expected: predicted.len(),
            actual: target.len(),
        });
    }

    validate_finite_slice("predicted", predicted)?;
    validate_finite_slice("target", target)?;

    let mut sum = 0.0;
    for (idx, (&pred, &tgt)) in predicted.iter().zip(target.iter()).enumerate() {
        let residual = pred - tgt;
        ensure_finite("residual", idx, residual)?;

        let sq = residual * residual;
        ensure_finite("squared_residual", idx, sq)?;

        sum += sq;
        ensure_finite("mse_sum", idx, sum)?;
    }

    let mse = sum / predicted.len() as Scalar;
    ensure_finite("mse", 0, mse)?;
    Ok(mse)
}

pub fn twin_critic_mse_losses(
    predicted_qs: &QPairBatch,
    target: &TargetBatch,
) -> Result<CriticLosses, EacError> {
    let batch = validate_q_pair(predicted_qs)?;
    if target.y.len() != batch {
        return Err(EacError::LengthMismatch {
            name: "target.y",
            expected: batch,
            actual: target.y.len(),
        });
    }

    validate_finite_slice("target.y", &target.y)?;

    let loss_q1 = mse_loss(&predicted_qs.q1, &target.y)?;
    let loss_q2 = mse_loss(&predicted_qs.q2, &target.y)?;

    Ok(CriticLosses { loss_q1, loss_q2 })
}

fn validate_rewards_and_masks(
    rewards: &[Scalar],
    masks: &[Scalar],
    expected_batch: usize,
) -> Result<(), EacError> {
    if rewards.len() != expected_batch {
        return Err(EacError::LengthMismatch {
            name: "rewards",
            expected: expected_batch,
            actual: rewards.len(),
        });
    }

    if masks.len() != expected_batch {
        return Err(EacError::LengthMismatch {
            name: "masks",
            expected: expected_batch,
            actual: masks.len(),
        });
    }

    validate_finite_slice("rewards", rewards)?;
    validate_finite_slice("masks", masks)?;

    for &mask in masks {
        validate_probability("masks", mask)?;
    }

    Ok(())
}

fn ensure_finite(name: &'static str, index: usize, value: Scalar) -> Result<(), EacError> {
    if !value.is_finite() {
        return Err(EacError::NonFiniteValue { name, index });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;

    fn target_qs() -> QPairBatch {
        QPairBatch {
            q1: vec![4.0, 6.0],
            q2: vec![2.0, 8.0],
        }
    }

    #[test]
    fn td3_target_hand_checkable() {
        let rewards = vec![1.0, 2.0];
        let masks = vec![1.0, 1.0];
        let out = td3_targets(&rewards, &masks, 0.5, &target_qs()).expect("target should compute");

        assert_eq!(out.y, vec![2.0, 5.0]);
    }

    #[test]
    fn td3_terminal_mask_removes_bootstrap() {
        let rewards = vec![1.0, -3.0];
        let masks = vec![0.0, 1.0];
        let out = td3_targets(&rewards, &masks, 0.99, &target_qs()).expect("target should compute");

        assert_abs_diff_eq!(out.y[0], rewards[0], epsilon = 1e-12);
    }

    #[test]
    fn sac_target_hand_checkable() {
        let rewards = vec![1.0, 2.0];
        let masks = vec![1.0, 1.0];
        let next_logp = vec![-1.0, -0.5];
        let out = sac_targets(&rewards, &masks, 0.5, 0.2, &target_qs(), &next_logp)
            .expect("target should compute");

        assert_abs_diff_eq!(out.y[0], 2.1, epsilon = 1e-12);
        assert_abs_diff_eq!(out.y[1], 5.05, epsilon = 1e-12);
    }

    #[test]
    fn mse_loss_hand_checkable() {
        let predicted = vec![1.0, 2.0, 3.0];
        let target = vec![1.0, 1.0, 5.0];
        let mse = mse_loss(&predicted, &target).expect("mse should compute");

        assert_abs_diff_eq!(mse, 5.0 / 3.0, epsilon = 1e-12);
    }

    #[test]
    fn reward_length_mismatch_rejected() {
        let rewards = vec![1.0];
        let masks = vec![1.0];
        let result = td3_targets(&rewards, &masks, 0.5, &target_qs());
        assert_eq!(
            result,
            Err(EacError::LengthMismatch {
                name: "rewards",
                expected: 2,
                actual: 1,
            })
        );
    }

    #[test]
    fn invalid_gamma_rejected() {
        let rewards = vec![1.0, 2.0];
        let masks = vec![1.0, 1.0];
        let result = td3_targets(&rewards, &masks, 1.1, &target_qs());
        assert_eq!(result, Err(EacError::InvalidDiscount { value: 1.1 }));
    }

    #[test]
    fn sac_logp_mismatch_rejected() {
        let rewards = vec![1.0, 2.0];
        let masks = vec![1.0, 1.0];
        let next_logp = vec![-1.0];

        let result = sac_targets(&rewards, &masks, 0.5, 0.2, &target_qs(), &next_logp);
        assert_eq!(
            result,
            Err(EacError::LengthMismatch {
                name: "next_logp",
                expected: 2,
                actual: 1,
            })
        );
    }

    #[test]
    fn numeric_stability_large_residual() {
        let predicted = vec![Scalar::MAX];
        let target = vec![-Scalar::MAX];
        let result = mse_loss(&predicted, &target);

        assert_eq!(
            result,
            Err(EacError::NonFiniteValue {
                name: "residual",
                index: 0,
            })
        );
    }

    #[test]
    fn tolerance_correctness_decimal_target() {
        let rewards = vec![1.25, -0.75];
        let masks = vec![0.5, 1.0];
        let qs = QPairBatch {
            q1: vec![2.4, 3.6],
            q2: vec![1.8, 4.2],
        };

        let out = td3_targets(&rewards, &masks, 0.9, &qs).expect("target should compute");
        assert_abs_diff_eq!(out.y[0], 2.06, epsilon = 1e-12);
        assert_abs_diff_eq!(out.y[1], 2.49, epsilon = 1e-12);
    }
}

#[cfg(all(test, feature = "proptest"))]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    fn qpair_from_mins(mins: &[Scalar]) -> QPairBatch {
        QPairBatch {
            q1: mins.to_vec(),
            q2: mins.to_vec(),
        }
    }

    proptest! {
        #[test]
        fn mask_zero_implies_target_equals_reward(
            rows in proptest::collection::vec((-1e6f64..1e6f64, -1e6f64..1e6f64), 1..64),
            gamma in 0.0f64..=1.0f64,
        ) {
            let rewards: Vec<Scalar> = rows.iter().map(|(r, _)| *r).collect();
            let mins: Vec<Scalar> = rows.iter().map(|(_, m)| *m).collect();
            let masks = vec![0.0; rewards.len()];
            let qs = qpair_from_mins(&mins);

            let out = td3_targets(&rewards, &masks, gamma, &qs).expect("target should compute");
            for (a, b) in out.y.iter().zip(rewards.iter()) {
                prop_assert!((*a - *b).abs() <= 1e-12);
            }
        }

        #[test]
        fn gamma_zero_implies_targets_equal_rewards(
            rows in proptest::collection::vec(
                (-1e6f64..1e6f64, 0.0f64..=1.0f64, -1e6f64..1e6f64),
                1..64
            ),
        ) {
            let rewards: Vec<Scalar> = rows.iter().map(|(r, _, _)| *r).collect();
            let masks: Vec<Scalar> = rows.iter().map(|(_, m, _)| *m).collect();
            let mins: Vec<Scalar> = rows.iter().map(|(_, _, q)| *q).collect();
            let qs = qpair_from_mins(&mins);

            let out = td3_targets(&rewards, &masks, 0.0, &qs).expect("target should compute");
            for (a, b) in out.y.iter().zip(rewards.iter()) {
                prop_assert!((*a - *b).abs() <= 1e-12);
            }
        }

        #[test]
        fn td3_target_monotonic_in_target_min_when_mask_gamma_nonnegative(
            rows in proptest::collection::vec(
                (-1e5f64..1e5f64, 0.0f64..=1.0f64, -1e5f64..1e5f64, 0.0f64..1e5f64),
                1..64
            ),
            gamma in 0.0f64..=1.0f64,
        ) {
            let rewards: Vec<Scalar> = rows.iter().map(|(r, _, _, _)| *r).collect();
            let masks: Vec<Scalar> = rows.iter().map(|(_, m, _, _)| *m).collect();
            let base_mins: Vec<Scalar> = rows.iter().map(|(_, _, q, _)| *q).collect();
            let deltas: Vec<Scalar> = rows.iter().map(|(_, _, _, d)| *d).collect();

            let higher_mins: Vec<Scalar> = base_mins.iter().zip(deltas.iter()).map(|(m, d)| m + d).collect();
            let qs_lo = qpair_from_mins(&base_mins);
            let qs_hi = qpair_from_mins(&higher_mins);

            let y_lo = td3_targets(&rewards, &masks, gamma, &qs_lo).expect("target should compute");
            let y_hi = td3_targets(&rewards, &masks, gamma, &qs_hi).expect("target should compute");

            for (a, b) in y_lo.y.iter().zip(y_hi.y.iter()) {
                prop_assert!(*b + 1e-10 >= *a);
            }
        }

        #[test]
        fn mse_is_nonnegative(
            rows in proptest::collection::vec((-1e4f64..1e4f64, -1e4f64..1e4f64), 1..128),
        ) {
            let predicted: Vec<Scalar> = rows.iter().map(|(p, _)| *p).collect();
            let target: Vec<Scalar> = rows.iter().map(|(_, t)| *t).collect();
            let mse = mse_loss(&predicted, &target).expect("mse should compute");
            prop_assert!(mse >= 0.0);
        }
    }
}
