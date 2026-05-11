use crate::core::{GameSpec, NashQError, TransitionSample, checked_joint_action_count};
use crate::equilibrium::EquilibriumSolver;
use crate::operator::compute_targets;
use crate::table::{QTables, encode_joint_action};
use core::mem::size_of;

/// Dense-storage complexity summary for one game specification.
#[derive(Clone, Debug, PartialEq)]
pub struct ComplexityReport {
    pub num_players: usize,
    pub num_states: usize,
    pub joint_action_count: usize,
    pub q_entries: usize,
    pub visit_entries: usize,
    pub q_bytes: usize,
    pub visit_bytes: usize,
}

/// Residual diagnostics for one observed sample.
#[derive(Clone, Debug, PartialEq)]
pub struct ResidualReport {
    pub joint_action_index: usize,
    pub residuals: Vec<f64>,
    pub max_residual: f64,
    pub targets: Vec<f64>,
}

/// Empirical contraction check summary over a finite sample set.
#[derive(Clone, Debug, PartialEq)]
pub struct ContractionDiagnostic {
    pub lhs: f64,
    pub rhs: f64,
    pub passed: bool,
    pub margin: f64,
}

/// Returns `||Q - Q_hat||_inf`.
pub fn q_max_norm(q: &QTables, q_hat: &QTables) -> Result<f64, NashQError> {
    let norm = q.max_abs_diff(q_hat)?;
    if !norm.is_finite() || norm < 0.0 {
        return Err(NashQError::NonFiniteFloat);
    }
    Ok(norm)
}

/// Computes per-player residuals at one sample using current targets.
pub fn sample_residual<S: EquilibriumSolver>(
    spec: &GameSpec,
    q: &QTables,
    solver: &S,
    sample: &TransitionSample,
) -> Result<ResidualReport, NashQError> {
    sample.validate(spec)?;
    validate_q_shape(spec, q)?;

    let joint_action_index = encode_joint_action(spec, &sample.joint_action)?;
    let targets_bundle = compute_targets(spec, q, solver, sample)?;

    if targets_bundle.targets.len() != spec.num_players {
        return Err(NashQError::DimensionMismatch);
    }

    let mut residuals = Vec::with_capacity(spec.num_players);
    let mut max_residual = 0.0_f64;
    for k in 0..spec.num_players {
        let q_value = q.get(k, sample.state, joint_action_index)?;
        let residual = (q_value - targets_bundle.targets[k]).abs();
        if !residual.is_finite() {
            return Err(NashQError::NonFiniteFloat);
        }
        if residual > max_residual {
            max_residual = residual;
        }
        residuals.push(residual);
    }

    Ok(ResidualReport {
        joint_action_index,
        residuals,
        max_residual,
        targets: targets_bundle.targets,
    })
}

/// Returns storage complexity for Q-tables and visit counters.
pub fn complexity_report(spec: &GameSpec) -> Result<ComplexityReport, NashQError> {
    let joint_action_count = checked_joint_action_count(&spec.action_counts)?;

    let q_entries = spec
        .num_players
        .checked_mul(spec.num_states)
        .and_then(|x| x.checked_mul(joint_action_count))
        .ok_or(NashQError::CounterOverflow)?;

    let visit_entries = spec
        .num_states
        .checked_mul(joint_action_count)
        .ok_or(NashQError::CounterOverflow)?;

    let q_bytes = q_entries
        .checked_mul(size_of::<f64>())
        .ok_or(NashQError::CounterOverflow)?;

    let visit_bytes = visit_entries
        .checked_mul(size_of::<u64>())
        .ok_or(NashQError::CounterOverflow)?;

    Ok(ComplexityReport {
        num_players: spec.num_players,
        num_states: spec.num_states,
        joint_action_count,
        q_entries,
        visit_entries,
        q_bytes,
        visit_bytes,
    })
}

/// Empirical contraction diagnostic over provided samples.
///
/// `lhs = max_samples |P_t(Q) - P_t(Q_hat)|`, `rhs = beta * ||Q - Q_hat||_inf`.
pub fn empirical_contraction_check<S: EquilibriumSolver>(
    spec: &GameSpec,
    q: &QTables,
    q_hat: &QTables,
    solver: &S,
    samples: &[TransitionSample],
) -> Result<ContractionDiagnostic, NashQError> {
    validate_q_shape(spec, q)?;
    validate_q_shape(spec, q_hat)?;

    let rhs = spec.discount * q_max_norm(q, q_hat)?;
    if !rhs.is_finite() {
        return Err(NashQError::NonFiniteFloat);
    }

    let mut lhs = 0.0_f64;
    for sample in samples {
        sample.validate(spec)?;
        let t_q = compute_targets(spec, q, solver, sample)?;
        let t_q_hat = compute_targets(spec, q_hat, solver, sample)?;
        if t_q.targets.len() != spec.num_players || t_q_hat.targets.len() != spec.num_players {
            return Err(NashQError::DimensionMismatch);
        }

        for k in 0..spec.num_players {
            let delta = (t_q.targets[k] - t_q_hat.targets[k]).abs();
            if !delta.is_finite() {
                return Err(NashQError::NonFiniteFloat);
            }
            if delta > lhs {
                lhs = delta;
            }
        }
    }

    let margin = rhs - lhs;
    if !margin.is_finite() {
        return Err(NashQError::NonFiniteFloat);
    }

    Ok(ContractionDiagnostic {
        lhs,
        rhs,
        passed: lhs <= rhs + spec.tolerance,
        margin,
    })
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
    use crate::table::QTables;
    use approx::assert_abs_diff_eq;
    use proptest::prelude::*;

    fn spec_2p() -> GameSpec {
        GameSpec::new(2, 1, vec![2, 2], 0.9, 1e-10).expect("spec")
    }

    fn seeded_q_for_global() -> QTables {
        let spec = spec_2p();
        let mut q = QTables::zeros(&spec).expect("q");
        q.set(0, 0, 0, 5.0).expect("set");
        q.set(0, 0, 1, 0.0).expect("set");
        q.set(0, 0, 2, 1.0).expect("set");
        q.set(0, 0, 3, 2.0).expect("set");
        q.set(1, 0, 0, 4.0).expect("set");
        q.set(1, 0, 1, 3.0).expect("set");
        q.set(1, 0, 2, 0.0).expect("set");
        q.set(1, 0, 3, 2.0).expect("set");
        q
    }

    fn sample_2p() -> TransitionSample {
        TransitionSample {
            state: 0,
            joint_action: vec![0, 0],
            rewards: vec![1.0, 2.0],
            next_state: 0,
        }
    }

    #[test]
    fn q_max_norm_zero_for_identical_tables() {
        let spec = spec_2p();
        let q = QTables::zeros(&spec).expect("q");
        let norm = q_max_norm(&q, &q).expect("norm");
        assert_abs_diff_eq!(norm, 0.0, epsilon = 1e-12);
    }

    #[test]
    fn q_max_norm_hand_checked() {
        let spec = spec_2p();
        let mut q = QTables::zeros(&spec).expect("q");
        let mut q_hat = QTables::zeros(&spec).expect("q_hat");
        q.set(0, 0, 0, 3.0).expect("set");
        q_hat.set(0, 0, 0, -1.0).expect("set");
        q_hat.set(1, 0, 1, 2.0).expect("set");

        let norm = q_max_norm(&q, &q_hat).expect("norm");
        assert_abs_diff_eq!(norm, 4.0, epsilon = 1e-12);
    }

    #[test]
    fn q_max_norm_rejects_shape_mismatch() {
        let q =
            QTables::zeros(&GameSpec::new(1, 1, vec![2], 0.9, 1e-10).expect("spec")).expect("q");
        let q_hat =
            QTables::zeros(&GameSpec::new(1, 2, vec![2], 0.9, 1e-10).expect("spec")).expect("q");
        let err = q_max_norm(&q, &q_hat).expect_err("mismatch");
        assert_eq!(err, NashQError::DimensionMismatch);
    }

    #[test]
    fn complexity_report_hand_checked() {
        let spec = GameSpec::new(2, 3, vec![2, 4], 0.9, 1e-10).expect("spec");
        let report = complexity_report(&spec).expect("report");
        assert_eq!(report.num_players, 2);
        assert_eq!(report.num_states, 3);
        assert_eq!(report.joint_action_count, 8);
        assert_eq!(report.q_entries, 48);
        assert_eq!(report.visit_entries, 24);
        assert_eq!(report.q_bytes, 48 * 8);
        assert_eq!(report.visit_bytes, 24 * 8);
    }

    #[test]
    fn sample_residual_hand_checked() {
        let spec = spec_2p();
        let q = seeded_q_for_global();
        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);

        let report = sample_residual(&spec, &q, &solver, &sample_2p()).expect("residual");
        assert_eq!(report.joint_action_index, 0);
        assert_abs_diff_eq!(report.targets[0], 5.5, epsilon = 1e-12);
        assert_abs_diff_eq!(report.targets[1], 5.6, epsilon = 1e-12);
        assert_abs_diff_eq!(report.residuals[0], 0.5, epsilon = 1e-12);
        assert_abs_diff_eq!(report.residuals[1], 1.6, epsilon = 1e-12);
        assert_abs_diff_eq!(report.max_residual, 1.6, epsilon = 1e-12);
    }

    #[test]
    fn sample_residual_rejects_invalid_sample() {
        let spec = spec_2p();
        let q = seeded_q_for_global();
        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
        let bad = TransitionSample {
            state: 0,
            joint_action: vec![0],
            rewards: vec![1.0, 2.0],
            next_state: 0,
        };
        let err = sample_residual(&spec, &q, &solver, &bad).expect_err("invalid");
        assert_eq!(err, NashQError::DimensionMismatch);
    }

    #[test]
    fn empirical_contraction_equal_tables_passes() {
        let spec = spec_2p();
        let q = seeded_q_for_global();
        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
        let samples = vec![sample_2p()];

        let diag =
            empirical_contraction_check(&spec, &q, &q, &solver, &samples).expect("diagnostic");
        assert_abs_diff_eq!(diag.lhs, 0.0, epsilon = 1e-12);
        assert_abs_diff_eq!(diag.rhs, 0.0, epsilon = 1e-12);
        assert!(diag.passed);
        assert_abs_diff_eq!(diag.margin, 0.0, epsilon = 1e-12);
    }

    #[test]
    fn diagnostics_do_not_mutate_q() {
        let spec = spec_2p();
        let q = seeded_q_for_global();
        let q_hat = q.clone();
        let q_before = q.clone();
        let q_hat_before = q_hat.clone();
        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
        let sample = sample_2p();

        let _ = sample_residual(&spec, &q, &solver, &sample).expect("residual");
        let _ =
            empirical_contraction_check(&spec, &q, &q_hat, &solver, core::slice::from_ref(&sample))
                .expect("diag");

        assert_eq!(q, q_before);
        assert_eq!(q_hat, q_hat_before);
    }

    #[test]
    fn complexity_report_rejects_overflow_spec() {
        let invalid_spec = GameSpec {
            num_players: 2,
            num_states: 1,
            action_counts: vec![usize::MAX, 2],
            discount: 0.9,
            tolerance: 1e-10,
        };

        let err = complexity_report(&invalid_spec).expect_err("overflow expected");
        assert_eq!(err, NashQError::JointActionCountOverflow);
    }

    proptest! {
        #[test]
        fn prop_norm_nonnegative_symmetric_zero_identical(
            values in proptest::collection::vec(-10.0f64..10.0f64, 12),
        ) {
            let spec = GameSpec::new(1, 4, vec![3], 0.9, 1e-10).expect("spec");
            let q = QTables::from_vec(&spec, values.clone()).expect("q");
            let mut reversed = values;
            reversed.reverse();
            let q_hat = QTables::from_vec(&spec, reversed).expect("q_hat");

            let d1 = q_max_norm(&q, &q_hat).expect("d1");
            let d2 = q_max_norm(&q_hat, &q).expect("d2");
            let dz = q_max_norm(&q, &q).expect("dz");

            prop_assert!(d1 >= 0.0);
            prop_assert!((d1 - d2).abs() <= 1e-12);
            prop_assert!(dz.abs() <= 1e-12);
        }

        #[test]
        fn prop_complexity_entries_match_n_m_j(
            num_players in 1usize..5,
            num_states in 1usize..6,
            action_count in 1usize..5,
        ) {
            let spec = GameSpec::new(num_players, num_states, vec![action_count; num_players], 0.9, 1e-10).expect("spec");
            let report = complexity_report(&spec).expect("report");

            let joint_count = action_count.pow(num_players as u32);
            let expected_q_entries = num_players * num_states * joint_count;
            let expected_visit_entries = num_states * joint_count;

            prop_assert_eq!(report.joint_action_count, joint_count);
            prop_assert_eq!(report.q_entries, expected_q_entries);
            prop_assert_eq!(report.visit_entries, expected_visit_entries);
        }

        #[test]
        fn prop_deterministic_diagnostics_repeatable(
            rewards in proptest::collection::vec(-1.0f64..1.0f64, 1..12),
        ) {
            let spec = GameSpec::new(1, 2, vec![3], 0.9, 1e-10).expect("spec");
            let mut q = QTables::zeros(&spec).expect("q");
            let mut q_hat = QTables::zeros(&spec).expect("q_hat");

            for idx in 0..spec.joint_action_count() {
                q.set(0, 0, idx, idx as f64).expect("set");
                q_hat.set(0, 0, idx, idx as f64 + 0.5).expect("set");
                q.set(0, 1, idx, (idx as f64) * 0.25).expect("set");
                q_hat.set(0, 1, idx, (idx as f64) * 0.25 + 0.5).expect("set");
            }

            let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
            let samples: Vec<TransitionSample> = rewards
                .iter()
                .enumerate()
                .map(|(t, r)| TransitionSample {
                    state: t % spec.num_states,
                    joint_action: vec![t % spec.action_counts[0]],
                    rewards: vec![*r],
                    next_state: (t + 1) % spec.num_states,
                })
                .collect();

            let d1 = empirical_contraction_check(&spec, &q, &q_hat, &solver, &samples).expect("d1");
            let d2 = empirical_contraction_check(&spec, &q, &q_hat, &solver, &samples).expect("d2");
            prop_assert_eq!(d1, d2);
        }
    }
}
