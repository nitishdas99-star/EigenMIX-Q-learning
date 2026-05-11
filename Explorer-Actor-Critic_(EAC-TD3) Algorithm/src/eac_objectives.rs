use crate::core::{
    EacError, ObjectiveValue, QPairBatch, Scalar, validate_finite_slice, validate_nonnegative,
};
use crate::q_stats::q_pair_stats;

#[derive(Debug, Clone, PartialEq)]
pub struct ObjectiveRows {
    pub row_scores: Vec<Scalar>,
    pub value: ObjectiveValue,
}

pub fn eac_td3_actor_objective(qs: &QPairBatch, beta: Scalar) -> Result<ObjectiveRows, EacError> {
    validate_nonnegative("beta", beta)?;
    let stats = q_pair_stats(qs)?;

    let mut row_scores = Vec::with_capacity(stats.mins.len());
    for (idx, (&q_min, &std)) in stats.mins.iter().zip(stats.stds.iter()).enumerate() {
        let score = q_min - beta * std;
        ensure_finite_score("td3_actor_score", idx, score)?;
        row_scores.push(score);
    }

    rows_to_objective("td3_actor_score", row_scores)
}

pub fn eac_explorer_objective(qs: &QPairBatch) -> Result<ObjectiveRows, EacError> {
    let stats = q_pair_stats(qs)?;

    let mut row_scores = Vec::with_capacity(stats.maxs.len());
    for (idx, &q_max) in stats.maxs.iter().enumerate() {
        ensure_finite_score("explorer_score", idx, q_max)?;
        row_scores.push(q_max);
    }

    rows_to_objective("explorer_score", row_scores)
}

pub fn eac_sac_actor_objective(
    qs: &QPairBatch,
    logp: &[Scalar],
    alpha: Scalar,
    beta: Scalar,
    actor_q_override: Option<&[Scalar]>,
) -> Result<ObjectiveRows, EacError> {
    validate_nonnegative("alpha", alpha)?;
    validate_nonnegative("beta", beta)?;
    validate_finite_slice("logp", logp)?;

    let stats = q_pair_stats(qs)?;
    let n = stats.mins.len();

    if logp.len() != n {
        return Err(EacError::LengthMismatch {
            name: "logp",
            expected: n,
            actual: logp.len(),
        });
    }

    let actor_q: &[Scalar] = match actor_q_override {
        Some(override_q) => {
            validate_finite_slice("actor_q_override", override_q)?;
            if override_q.len() != n {
                return Err(EacError::LengthMismatch {
                    name: "actor_q_override",
                    expected: n,
                    actual: override_q.len(),
                });
            }
            override_q
        }
        None => &stats.mins,
    };

    let mut row_scores = Vec::with_capacity(n);
    for idx in 0..n {
        let score = actor_q[idx] - alpha * logp[idx] - beta * stats.stds[idx];
        ensure_finite_score("sac_actor_score", idx, score)?;
        row_scores.push(score);
    }

    rows_to_objective("sac_actor_score", row_scores)
}

fn rows_to_objective(
    name: &'static str,
    row_scores: Vec<Scalar>,
) -> Result<ObjectiveRows, EacError> {
    if row_scores.is_empty() {
        return Err(EacError::EmptyBatch);
    }

    validate_finite_slice(name, &row_scores)?;

    let score = row_scores.iter().sum::<Scalar>() / row_scores.len() as Scalar;
    ensure_finite_score(name, 0, score)?;

    let loss_for_minimizer = -score;
    ensure_finite_score("objective_loss", 0, loss_for_minimizer)?;

    Ok(ObjectiveRows {
        row_scores,
        value: ObjectiveValue {
            score,
            loss_for_minimizer,
        },
    })
}

fn ensure_finite_score(name: &'static str, index: usize, value: Scalar) -> Result<(), EacError> {
    if !value.is_finite() {
        return Err(EacError::NonFiniteValue { name, index });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;

    fn sample_qs() -> QPairBatch {
        QPairBatch {
            q1: vec![2.0, 4.0],
            q2: vec![1.0, 6.0],
        }
    }

    #[test]
    fn td3_actor_hand_checkable() {
        let out = eac_td3_actor_objective(&sample_qs(), 2.0).expect("objective should compute");

        assert_abs_diff_eq!(out.row_scores[0], 0.0, epsilon = 1e-12);
        assert_abs_diff_eq!(out.row_scores[1], 2.0, epsilon = 1e-12);
        assert_abs_diff_eq!(out.value.score, 1.0, epsilon = 1e-12);
        assert_abs_diff_eq!(out.value.loss_for_minimizer, -1.0, epsilon = 1e-12);
    }

    #[test]
    fn explorer_hand_checkable() {
        let out = eac_explorer_objective(&sample_qs()).expect("objective should compute");

        assert_eq!(out.row_scores, vec![2.0, 6.0]);
        assert_abs_diff_eq!(out.value.score, 4.0, epsilon = 1e-12);
        assert_abs_diff_eq!(out.value.loss_for_minimizer, -4.0, epsilon = 1e-12);
    }

    #[test]
    fn beta_zero_actor_equals_mean_min() {
        let out = eac_td3_actor_objective(&sample_qs(), 0.0).expect("objective should compute");
        assert_abs_diff_eq!(out.value.score, 2.5, epsilon = 1e-12);
    }

    #[test]
    fn equal_q_values_no_uncertainty_penalty() {
        let qs = QPairBatch {
            q1: vec![3.0, 5.0],
            q2: vec![3.0, 5.0],
        };

        let out = eac_td3_actor_objective(&qs, 10.0).expect("objective should compute");
        assert_eq!(out.row_scores, vec![3.0, 5.0]);
        assert_abs_diff_eq!(out.value.score, 4.0, epsilon = 1e-12);
    }

    #[test]
    fn negative_beta_rejected() {
        let result = eac_td3_actor_objective(&sample_qs(), -0.1);
        assert_eq!(
            result,
            Err(EacError::InvalidNonnegative {
                name: "beta",
                value: -0.1,
            })
        );
    }

    #[test]
    fn sac_actor_hand_checkable() {
        let logp = vec![-1.0, -0.5];
        let out = eac_sac_actor_objective(&sample_qs(), &logp, 0.2, 2.0, None)
            .expect("objective should compute");

        assert_abs_diff_eq!(out.row_scores[0], 0.2, epsilon = 1e-12);
        assert_abs_diff_eq!(out.row_scores[1], 2.1, epsilon = 1e-12);
        assert_abs_diff_eq!(out.value.score, 1.15, epsilon = 1e-12);
        assert_abs_diff_eq!(out.value.loss_for_minimizer, -1.15, epsilon = 1e-12);
    }

    #[test]
    fn sac_logp_length_mismatch_rejected() {
        let result = eac_sac_actor_objective(&sample_qs(), &[-0.2], 0.1, 0.1, None);
        assert_eq!(
            result,
            Err(EacError::LengthMismatch {
                name: "logp",
                expected: 2,
                actual: 1,
            })
        );
    }

    #[test]
    fn numeric_stability_large_beta() {
        let result = eac_td3_actor_objective(&sample_qs(), Scalar::MAX);
        assert_eq!(
            result,
            Err(EacError::NonFiniteValue {
                name: "td3_actor_score",
                index: 0,
            })
        );
    }

    #[test]
    fn tolerance_correctness_decimal_scores() {
        let qs = QPairBatch {
            q1: vec![1.1, 2.2, 3.3],
            q2: vec![1.0, 2.0, 3.0],
        };
        let out = eac_td3_actor_objective(&qs, 0.3).expect("objective should compute");

        // scores: 0.985, 1.97, 2.955
        assert_abs_diff_eq!(out.row_scores[0], 0.985, epsilon = 1e-12);
        assert_abs_diff_eq!(out.row_scores[1], 1.97, epsilon = 1e-12);
        assert_abs_diff_eq!(out.row_scores[2], 2.955, epsilon = 1e-12);
        assert_abs_diff_eq!(out.value.score, 1.97, epsilon = 1e-12);
        assert_abs_diff_eq!(out.value.loss_for_minimizer, -1.97, epsilon = 1e-12);
    }
}

#[cfg(all(test, feature = "proptest"))]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    fn valid_q_pair(values: &[(Scalar, Scalar)]) -> QPairBatch {
        QPairBatch {
            q1: values.iter().map(|(a, _)| *a).collect(),
            q2: values.iter().map(|(_, b)| *b).collect(),
        }
    }

    proptest! {
        #[test]
        fn actor_score_beta_zero_equals_mean_min(
            q_pairs in proptest::collection::vec((-1e6f64..1e6f64, -1e6f64..1e6f64), 1..64),
        ) {
            let qs = valid_q_pair(&q_pairs);

            let out = eac_td3_actor_objective(&qs, 0.0).expect("objective should compute");
            let expected_mean_min = q_pairs
                .iter()
                .map(|(a, b)| a.min(*b))
                .sum::<Scalar>()
                / q_pairs.len() as Scalar;

            prop_assert!((out.value.score - expected_mean_min).abs() <= 1e-9);
        }

        #[test]
        fn increasing_beta_cannot_increase_td3_actor_score(
            q_pairs in proptest::collection::vec((-1e6f64..1e6f64, -1e6f64..1e6f64), 1..64),
            beta_lo in 0.0f64..10.0f64,
            beta_hi in 0.0f64..10.0f64,
        ) {
            let qs = valid_q_pair(&q_pairs);
            let (b0, b1) = if beta_lo <= beta_hi { (beta_lo, beta_hi) } else { (beta_hi, beta_lo) };

            let s0 = eac_td3_actor_objective(&qs, b0).expect("objective should compute").value.score;
            let s1 = eac_td3_actor_objective(&qs, b1).expect("objective should compute").value.score;

            prop_assert!(s1 <= s0 + 1e-9);
        }

        #[test]
        fn explorer_score_at_least_actor_score_for_nonnegative_beta(
            q_pairs in proptest::collection::vec((-1e6f64..1e6f64, -1e6f64..1e6f64), 1..64),
            beta in 0.0f64..10.0f64,
        ) {
            let qs = valid_q_pair(&q_pairs);
            let actor = eac_td3_actor_objective(&qs, beta).expect("objective should compute").value.score;
            let explorer = eac_explorer_objective(&qs).expect("objective should compute").value.score;

            prop_assert!(explorer + 1e-9 >= actor);
        }

        #[test]
        fn sac_actor_score_increases_with_alpha_if_logp_negative(
            q_pairs in proptest::collection::vec((-1e6f64..1e6f64, -1e6f64..1e6f64), 1..64),
            alpha_lo in 0.0f64..5.0f64,
            alpha_hi in 0.0f64..5.0f64,
            beta in 0.0f64..5.0f64,
        ) {
            let qs = valid_q_pair(&q_pairs);
            let n = q_pairs.len();
            let logp = vec![-0.7; n];

            let (a0, a1) = if alpha_lo <= alpha_hi { (alpha_lo, alpha_hi) } else { (alpha_hi, alpha_lo) };
            let s0 = eac_sac_actor_objective(&qs, &logp, a0, beta, None)
                .expect("objective should compute")
                .value
                .score;
            let s1 = eac_sac_actor_objective(&qs, &logp, a1, beta, None)
                .expect("objective should compute")
                .value
                .score;

            prop_assert!(s1 + 1e-9 >= s0);
        }

        #[test]
        fn loss_is_always_negative_score(
            q_pairs in proptest::collection::vec((-1e6f64..1e6f64, -1e6f64..1e6f64), 1..64),
            beta in 0.0f64..10.0f64,
        ) {
            let qs = valid_q_pair(&q_pairs);
            let out = eac_td3_actor_objective(&qs, beta).expect("objective should compute");
            prop_assert!((out.value.loss_for_minimizer + out.value.score).abs() <= 1e-12);
        }
    }
}
