use crate::core::{EacError, QPairBatch, Scalar, validate_finite_slice};

#[derive(Debug, Clone, PartialEq)]
pub struct QPairStatsBatch {
    pub mins: Vec<Scalar>,
    pub maxs: Vec<Scalar>,
    pub means: Vec<Scalar>,
    pub stds: Vec<Scalar>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QPairStatsSummary {
    pub mean_min: Scalar,
    pub mean_max: Scalar,
    pub mean_mean: Scalar,
    pub mean_std: Scalar,
}

pub fn validate_q_pair(qs: &QPairBatch) -> Result<usize, EacError> {
    if qs.q1.is_empty() && qs.q2.is_empty() {
        return Err(EacError::EmptyBatch);
    }

    let batch = qs.q1.len();
    if qs.q2.len() != batch {
        return Err(EacError::LengthMismatch {
            name: "q2",
            expected: batch,
            actual: qs.q2.len(),
        });
    }

    validate_finite_slice("q1", &qs.q1)?;
    validate_finite_slice("q2", &qs.q2)?;
    Ok(batch)
}

pub fn q_pair_stats(qs: &QPairBatch) -> Result<QPairStatsBatch, EacError> {
    let batch = validate_q_pair(qs)?;

    let mut mins = Vec::with_capacity(batch);
    let mut maxs = Vec::with_capacity(batch);
    let mut means = Vec::with_capacity(batch);
    let mut stds = Vec::with_capacity(batch);

    for (idx, (&q1, &q2)) in qs.q1.iter().zip(&qs.q2).enumerate() {
        let min_q = q1.min(q2);
        let max_q = q1.max(q2);
        let mean_q = 0.5 * (q1 + q2);
        let std_q = twin_std(q1, q2)?;

        ensure_finite_scalar("mins", idx, min_q)?;
        ensure_finite_scalar("maxs", idx, max_q)?;
        ensure_finite_scalar("means", idx, mean_q)?;
        ensure_finite_scalar("stds", idx, std_q)?;

        mins.push(min_q);
        maxs.push(max_q);
        means.push(mean_q);
        stds.push(std_q);
    }

    Ok(QPairStatsBatch {
        mins,
        maxs,
        means,
        stds,
    })
}

pub fn q_pair_summary(qs: &QPairBatch) -> Result<QPairStatsSummary, EacError> {
    let stats = q_pair_stats(qs)?;
    let n = stats.mins.len() as Scalar;

    let mean_min = stats.mins.iter().sum::<Scalar>() / n;
    let mean_max = stats.maxs.iter().sum::<Scalar>() / n;
    let mean_mean = stats.means.iter().sum::<Scalar>() / n;
    let mean_std = stats.stds.iter().sum::<Scalar>() / n;

    ensure_finite_scalar("mean_min", 0, mean_min)?;
    ensure_finite_scalar("mean_max", 0, mean_max)?;
    ensure_finite_scalar("mean_mean", 0, mean_mean)?;
    ensure_finite_scalar("mean_std", 0, mean_std)?;

    Ok(QPairStatsSummary {
        mean_min,
        mean_max,
        mean_mean,
        mean_std,
    })
}

pub fn twin_std(q1: Scalar, q2: Scalar) -> Result<Scalar, EacError> {
    ensure_finite_scalar("q1", 0, q1)?;
    ensure_finite_scalar("q2", 0, q2)?;

    let diff = q1 - q2;
    ensure_finite_scalar("q_diff", 0, diff)?;

    let std = 0.5 * diff.abs();
    ensure_finite_scalar("std", 0, std)?;
    Ok(std)
}

fn ensure_finite_scalar(name: &'static str, index: usize, value: Scalar) -> Result<(), EacError> {
    if !value.is_finite() {
        return Err(EacError::NonFiniteValue { name, index });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;

    fn sample_q_pair() -> QPairBatch {
        QPairBatch {
            q1: vec![1.0, 3.0, -2.0],
            q2: vec![2.0, 1.0, -4.0],
        }
    }

    #[test]
    fn hand_checkable_stats_pair() {
        let qs = sample_q_pair();
        let stats = q_pair_stats(&qs).expect("stats should compute");

        assert_eq!(stats.mins, vec![1.0, 1.0, -4.0]);
        assert_eq!(stats.maxs, vec![2.0, 3.0, -2.0]);
        assert_eq!(stats.means, vec![1.5, 2.0, -3.0]);
        assert_eq!(stats.stds, vec![0.5, 1.0, 1.0]);

        let summary = q_pair_summary(&qs).expect("summary should compute");
        assert_abs_diff_eq!(summary.mean_min, -2.0 / 3.0, epsilon = 1e-12);
        assert_abs_diff_eq!(summary.mean_max, 1.0, epsilon = 1e-12);
        assert_abs_diff_eq!(summary.mean_mean, 1.0 / 6.0, epsilon = 1e-12);
        assert_abs_diff_eq!(summary.mean_std, 5.0 / 6.0, epsilon = 1e-12);
    }

    #[test]
    fn equal_q_values_have_zero_std() {
        let std = twin_std(7.5, 7.5).expect("std should compute");
        assert_abs_diff_eq!(std, 0.0, epsilon = 0.0);
    }

    #[test]
    fn single_row_batch_valid() {
        let qs = QPairBatch {
            q1: vec![3.5],
            q2: vec![2.5],
        };

        let n = validate_q_pair(&qs).expect("single row should validate");
        assert_eq!(n, 1);

        let stats = q_pair_stats(&qs).expect("stats should compute");
        assert_eq!(stats.mins, vec![2.5]);
        assert_eq!(stats.maxs, vec![3.5]);
        assert_eq!(stats.means, vec![3.0]);
        assert_eq!(stats.stds, vec![0.5]);
    }

    #[test]
    fn empty_q_pair_rejected() {
        let qs = QPairBatch {
            q1: vec![],
            q2: vec![],
        };

        let result = validate_q_pair(&qs);
        assert_eq!(result, Err(EacError::EmptyBatch));
    }

    #[test]
    fn dimension_mismatch_rejected() {
        let qs = QPairBatch {
            q1: vec![1.0, 2.0],
            q2: vec![1.0],
        };

        let result = validate_q_pair(&qs);
        assert_eq!(
            result,
            Err(EacError::LengthMismatch {
                name: "q2",
                expected: 2,
                actual: 1,
            })
        );
    }

    #[test]
    fn non_finite_q_rejected() {
        let qs = QPairBatch {
            q1: vec![1.0, Scalar::NAN],
            q2: vec![1.0, 2.0],
        };

        let result = validate_q_pair(&qs);
        assert_eq!(
            result,
            Err(EacError::NonFiniteValue {
                name: "q1",
                index: 1,
            })
        );
    }

    #[test]
    fn numeric_stability_large_opposite_values() {
        let result = twin_std(Scalar::MAX, -Scalar::MAX);
        assert_eq!(
            result,
            Err(EacError::NonFiniteValue {
                name: "q_diff",
                index: 0,
            })
        );
    }

    #[test]
    fn tolerance_correctness_for_std() {
        let q1 = 1.25;
        let q2 = -3.75;
        let std = twin_std(q1, q2).expect("std should compute");
        assert_abs_diff_eq!(std, (q1 - q2).abs() / 2.0, epsilon = 1e-12);
    }
}

#[cfg(all(test, feature = "proptest"))]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn q_min_le_mean_le_q_max(q1 in -1e6f64..1e6f64, q2 in -1e6f64..1e6f64) {
            let min_q = q1.min(q2);
            let max_q = q1.max(q2);
            let mean_q = 0.5 * (q1 + q2);
            prop_assert!(min_q <= mean_q);
            prop_assert!(mean_q <= max_q);
        }

        #[test]
        fn sigma_nonnegative(q1 in -1e6f64..1e6f64, q2 in -1e6f64..1e6f64) {
            let sigma = twin_std(q1, q2).expect("std should compute for bounded values");
            prop_assert!(sigma >= 0.0);
        }

        #[test]
        fn sigma_matches_half_absolute_difference(q1 in -1e6f64..1e6f64, q2 in -1e6f64..1e6f64) {
            let sigma = twin_std(q1, q2).expect("std should compute for bounded values");
            let expected = (q1 - q2).abs() / 2.0;
            prop_assert!((sigma - expected).abs() <= 1e-12);
        }

        #[test]
        fn symmetry_under_swapping_q1_q2(q1 in -1e6f64..1e6f64, q2 in -1e6f64..1e6f64) {
            let a = twin_std(q1, q2).expect("std should compute for bounded values");
            let b = twin_std(q2, q1).expect("std should compute for bounded values");
            prop_assert!((a - b).abs() <= 1e-12);

            let pair_ab = QPairBatch { q1: vec![q1], q2: vec![q2] };
            let pair_ba = QPairBatch { q1: vec![q2], q2: vec![q1] };
            let stats_ab = q_pair_stats(&pair_ab).expect("stats should compute");
            let stats_ba = q_pair_stats(&pair_ba).expect("stats should compute");
            prop_assert!((stats_ab.mins[0] - stats_ba.mins[0]).abs() <= 1e-12);
            prop_assert!((stats_ab.maxs[0] - stats_ba.maxs[0]).abs() <= 1e-12);
            prop_assert!((stats_ab.means[0] - stats_ba.means[0]).abs() <= 1e-12);
            prop_assert!((stats_ab.stds[0] - stats_ba.stds[0]).abs() <= 1e-12);
        }
    }
}
