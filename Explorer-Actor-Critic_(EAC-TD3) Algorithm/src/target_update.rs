use crate::core::{EacError, Scalar, validate_finite_slice, validate_tau};

pub fn soft_update(
    current: &[Scalar],
    target: &[Scalar],
    tau: Scalar,
) -> Result<Vec<Scalar>, EacError> {
    validate_inputs(current, target, tau)?;

    let one_minus_tau = 1.0 - tau;
    let mut out = Vec::with_capacity(current.len());

    for (index, (&cur, &tgt)) in current.iter().zip(target.iter()).enumerate() {
        let updated = tau * cur + one_minus_tau * tgt;
        ensure_finite_output(index, updated)?;
        out.push(updated);
    }

    Ok(out)
}

pub fn soft_update_in_place(
    current: &[Scalar],
    target: &mut [Scalar],
    tau: Scalar,
) -> Result<(), EacError> {
    validate_inputs(current, target, tau)?;

    let one_minus_tau = 1.0 - tau;
    for (index, (&cur, tgt)) in current.iter().zip(target.iter_mut()).enumerate() {
        let updated = tau * cur + one_minus_tau * *tgt;
        ensure_finite_output(index, updated)?;
        *tgt = updated;
    }

    Ok(())
}

fn validate_inputs(current: &[Scalar], target: &[Scalar], tau: Scalar) -> Result<(), EacError> {
    validate_tau(tau)?;

    if current.is_empty() || target.is_empty() {
        return Err(EacError::EmptyBatch);
    }

    if current.len() != target.len() {
        return Err(EacError::LengthMismatch {
            name: "target",
            expected: current.len(),
            actual: target.len(),
        });
    }

    validate_finite_slice("current", current)?;
    validate_finite_slice("target", target)?;

    Ok(())
}

fn ensure_finite_output(index: usize, value: Scalar) -> Result<(), EacError> {
    if !value.is_finite() {
        return Err(EacError::NonFiniteValue {
            name: "soft_update_output",
            index,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;

    #[test]
    fn soft_update_hand_checkable() {
        let current = vec![2.0, 4.0];
        let target = vec![10.0, 20.0];
        let out = soft_update(&current, &target, 0.25).expect("update should succeed");

        assert_abs_diff_eq!(out[0], 8.0, epsilon = 1e-12);
        assert_abs_diff_eq!(out[1], 16.0, epsilon = 1e-12);
    }

    #[test]
    fn tau_zero_target_unchanged() {
        let current = vec![2.0, 4.0, 6.0];
        let target = vec![7.0, 8.0, 9.0];
        let out = soft_update(&current, &target, 0.0).expect("update should succeed");

        assert_eq!(out, target);
    }

    #[test]
    fn tau_one_target_equals_current() {
        let current = vec![2.0, 4.0, 6.0];
        let target = vec![7.0, 8.0, 9.0];
        let out = soft_update(&current, &target, 1.0).expect("update should succeed");

        assert_eq!(out, current);
    }

    #[test]
    fn length_mismatch_rejected() {
        let current = vec![1.0, 2.0];
        let target = vec![1.0];
        let result = soft_update(&current, &target, 0.5);

        assert_eq!(
            result,
            Err(EacError::LengthMismatch {
                name: "target",
                expected: 2,
                actual: 1,
            })
        );
    }

    #[test]
    fn invalid_tau_rejected() {
        let current = vec![1.0, 2.0];
        let target = vec![1.0, 2.0];
        let result = soft_update(&current, &target, 1.1);

        assert_eq!(result, Err(EacError::InvalidTau { value: 1.1 }));
    }

    #[test]
    fn non_finite_parameter_rejected() {
        let current = vec![1.0, Scalar::NAN];
        let target = vec![1.0, 2.0];
        let result = soft_update(&current, &target, 0.5);

        assert_eq!(
            result,
            Err(EacError::NonFiniteValue {
                name: "current",
                index: 1,
            })
        );
    }

    #[test]
    fn in_place_matches_out_of_place() {
        let current = vec![0.5, -1.0, 2.0];
        let target = vec![10.0, 20.0, 30.0];
        let expected = soft_update(&current, &target, 0.2).expect("update should succeed");

        let mut inplace = target.clone();
        soft_update_in_place(&current, &mut inplace, 0.2).expect("in-place update should succeed");
        assert_eq!(inplace, expected);
    }

    #[test]
    fn numeric_stability_extreme_parameters() {
        let current = vec![Scalar::MAX];
        let target = vec![-Scalar::MAX];
        let result = soft_update(&current, &target, 0.5).expect("update should remain finite");
        assert_eq!(result.len(), 1);
        assert_eq!(result[0], 0.0);
    }

    #[test]
    fn tolerance_correctness_decimal_tau() {
        let current = vec![1.0, 2.0];
        let target = vec![3.0, 4.0];
        let out = soft_update(&current, &target, 0.33).expect("update should succeed");

        assert_abs_diff_eq!(out[0], 2.34, epsilon = 1e-12);
        assert_abs_diff_eq!(out[1], 3.34, epsilon = 1e-12);
    }
}

#[cfg(all(test, feature = "proptest"))]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn output_lies_between_current_and_old_target(
            rows in proptest::collection::vec((-1e6f64..1e6f64, -1e6f64..1e6f64), 1..128),
            tau in 0.0f64..=1.0f64,
        ) {
            let current: Vec<Scalar> = rows.iter().map(|(c, _)| *c).collect();
            let target: Vec<Scalar> = rows.iter().map(|(_, t)| *t).collect();

            let out = soft_update(&current, &target, tau).expect("update should succeed");
            for ((&c, &t), &o) in current.iter().zip(target.iter()).zip(out.iter()) {
                let lo = c.min(t);
                let hi = c.max(t);
                prop_assert!(o >= lo - 1e-10);
                prop_assert!(o <= hi + 1e-10);
            }
        }

        #[test]
        fn tau_zero_identity_on_target(
            rows in proptest::collection::vec((-1e5f64..1e5f64, -1e5f64..1e5f64), 1..128),
        ) {
            let current: Vec<Scalar> = rows.iter().map(|(c, _)| *c).collect();
            let target: Vec<Scalar> = rows.iter().map(|(_, t)| *t).collect();

            let out = soft_update(&current, &target, 0.0).expect("update should succeed");
            prop_assert_eq!(out, target);
        }

        #[test]
        fn tau_one_copies_current(
            rows in proptest::collection::vec((-1e5f64..1e5f64, -1e5f64..1e5f64), 1..128),
        ) {
            let current: Vec<Scalar> = rows.iter().map(|(c, _)| *c).collect();
            let target: Vec<Scalar> = rows.iter().map(|(_, t)| *t).collect();

            let out = soft_update(&current, &target, 1.0).expect("update should succeed");
            prop_assert_eq!(out, current);
        }

        #[test]
        fn in_place_and_out_of_place_equivalent(
            rows in proptest::collection::vec((-1e5f64..1e5f64, -1e5f64..1e5f64), 1..128),
            tau in 0.0f64..=1.0f64,
        ) {
            let current: Vec<Scalar> = rows.iter().map(|(c, _)| *c).collect();
            let target: Vec<Scalar> = rows.iter().map(|(_, t)| *t).collect();

            let expected = soft_update(&current, &target, tau).expect("update should succeed");
            let mut inplace = target.clone();
            soft_update_in_place(&current, &mut inplace, tau).expect("in-place should succeed");

            prop_assert_eq!(expected, inplace);
        }
    }
}
