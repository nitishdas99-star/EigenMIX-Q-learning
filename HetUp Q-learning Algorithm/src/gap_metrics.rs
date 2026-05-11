use crate::core_types::{validate_state, HetUpError, OptimalActions, StateId};
use crate::q_table::{ensure_compatible, QTable};

/// Arithmetic mean over finite values.
pub fn mean(values: &[f64]) -> Result<f64, HetUpError> {
    if values.is_empty() {
        return Err(HetUpError::InvalidParameter);
    }
    if values.iter().any(|v| !v.is_finite()) {
        return Err(HetUpError::InvalidFloat);
    }
    let sum: f64 = values.iter().sum();
    Ok(sum / values.len() as f64)
}

/// Population standard deviation over finite values.
pub fn population_std(values: &[f64]) -> Result<f64, HetUpError> {
    let avg = mean(values)?;
    let variance = values
        .iter()
        .map(|v| {
            let d = *v - avg;
            d * d
        })
        .sum::<f64>()
        / values.len() as f64;
    let std = variance.sqrt();
    if !std.is_finite() {
        return Err(HetUpError::InvalidFloat);
    }
    Ok(std)
}

/// E8 action-gap metric for one state in one run.
pub fn action_gap_for_state(
    q1: &QTable,
    q2: &QTable,
    state: StateId,
    optimal_actions: &OptimalActions,
) -> Result<f64, HetUpError> {
    ensure_compatible(q1, q2)?;
    validate_state(q1.layout(), state)?;
    optimal_actions.validate(q1.layout())?;

    let row = QTable::average_row(q1, q2, state)?;
    let optimal_set = &optimal_actions.actions[state];
    let n_actions = row.len();

    let mut opt_values = Vec::with_capacity(optimal_set.len());
    let mut sub_values = Vec::with_capacity(n_actions.saturating_sub(optimal_set.len()));

    for (action, value) in row.into_iter().enumerate() {
        if optimal_set.contains(&action) {
            opt_values.push(value);
        } else {
            sub_values.push(value);
        }
    }

    if sub_values.is_empty() {
        return Err(HetUpError::MissingSuboptimalAction);
    }

    let opt_mean = mean(&opt_values)?;
    let sub_mean = mean(&sub_values)?;
    let gap = opt_mean - sub_mean;
    if !gap.is_finite() {
        return Err(HetUpError::InvalidFloat);
    }
    Ok(gap)
}

/// E8 normalized gap computed from multiple run-level gaps.
pub fn normalized_gap_from_gaps(gaps: &[f64]) -> Result<f64, HetUpError> {
    let avg = mean(gaps)?;
    let std = population_std(gaps)?;
    let normalized = avg / (1.0 + std);
    if !normalized.is_finite() {
        return Err(HetUpError::InvalidFloat);
    }
    Ok(normalized)
}

/// Single-run convenience normalized gap, where denominator is `1 + 0`.
pub fn normalized_gap_for_state_single_run(
    q1: &QTable,
    q2: &QTable,
    state: StateId,
    optimal_actions: &OptimalActions,
) -> Result<f64, HetUpError> {
    let gap = action_gap_for_state(q1, q2, state, optimal_actions)?;
    normalized_gap_from_gaps(&[gap])
}

#[cfg(test)]
mod tests {
    use approx::{assert_abs_diff_eq, assert_relative_eq};
    use proptest::prelude::*;

    use super::*;
    use crate::core_types::ActionLayout;

    fn layout3() -> ActionLayout {
        ActionLayout {
            actions_per_state: vec![3],
        }
    }

    #[test]
    fn action_gap_hand_checkable() {
        let q1 = QTable::from_values(layout3(), vec![vec![4.0, 1.0, 3.0]]).expect("q1");
        let q2 = QTable::from_values(layout3(), vec![vec![2.0, 1.0, 1.0]]).expect("q2");
        let optimal = OptimalActions {
            actions: vec![vec![0]],
        };
        let gap = action_gap_for_state(&q1, &q2, 0, &optimal).expect("gap");
        assert_abs_diff_eq!(gap, 1.5, epsilon = 1e-12);
    }

    #[test]
    fn multiple_optimal_actions_gap() {
        let layout = ActionLayout {
            actions_per_state: vec![4],
        };
        let q1 = QTable::from_values(layout.clone(), vec![vec![4.0, 0.0, 2.0, -2.0]]).expect("q1");
        let q2 = QTable::from_values(layout, vec![vec![2.0, 0.0, 4.0, -2.0]]).expect("q2");
        let optimal = OptimalActions {
            actions: vec![vec![0, 2]],
        };
        let gap = action_gap_for_state(&q1, &q2, 0, &optimal).expect("gap");
        assert_abs_diff_eq!(gap, 4.0, epsilon = 1e-12);
    }

    #[test]
    fn normalized_gap_zero_variance() {
        let normalized = normalized_gap_from_gaps(&[2.0, 2.0, 2.0]).expect("normalized");
        assert_abs_diff_eq!(normalized, 2.0, epsilon = 1e-12);
    }

    #[test]
    fn normalized_gap_hand_checkable() {
        // mean=2, std=1, normalized=2/(1+1)=1
        let normalized = normalized_gap_from_gaps(&[1.0, 3.0]).expect("normalized");
        assert_abs_diff_eq!(normalized, 1.0, epsilon = 1e-12);
    }

    #[test]
    fn missing_suboptimal_action_errors() {
        let q1 = QTable::from_values(layout3(), vec![vec![1.0, 2.0, 3.0]]).expect("q1");
        let q2 = QTable::from_values(layout3(), vec![vec![1.0, 2.0, 3.0]]).expect("q2");
        let optimal = OptimalActions {
            actions: vec![vec![0, 1, 2]],
        };
        assert!(matches!(
            action_gap_for_state(&q1, &q2, 0, &optimal),
            Err(HetUpError::MissingSuboptimalAction)
        ));
    }

    #[test]
    fn invalid_optimal_action_errors() {
        let q1 = QTable::from_values(layout3(), vec![vec![1.0, 2.0, 3.0]]).expect("q1");
        let q2 = QTable::from_values(layout3(), vec![vec![1.0, 2.0, 3.0]]).expect("q2");
        let optimal = OptimalActions {
            actions: vec![vec![99]],
        };
        assert!(matches!(
            action_gap_for_state(&q1, &q2, 0, &optimal),
            Err(HetUpError::InvalidAction)
        ));
    }

    #[test]
    fn empty_gaps_errors() {
        assert!(matches!(
            normalized_gap_from_gaps(&[]),
            Err(HetUpError::InvalidParameter)
        ));
    }

    #[test]
    fn numeric_stability_small_variance() {
        let gaps = [1.0, 1.0 + 1e-12, 1.0 - 1e-12];
        let normalized = normalized_gap_from_gaps(&gaps).expect("normalized");
        assert!(normalized.is_finite());
        assert_relative_eq!(normalized, 1.0, max_relative = 1e-9);
    }

    #[test]
    fn negative_gap_allowed() {
        let q1 = QTable::from_values(layout3(), vec![vec![0.0, 5.0, 4.0]]).expect("q1");
        let q2 = QTable::from_values(layout3(), vec![vec![0.0, 5.0, 4.0]]).expect("q2");
        let optimal = OptimalActions {
            actions: vec![vec![0]],
        };
        let gap = action_gap_for_state(&q1, &q2, 0, &optimal).expect("gap");
        assert!(gap < 0.0);
        assert_abs_diff_eq!(gap, -4.5, epsilon = 1e-12);
    }

    proptest! {
        #[test]
        fn normalized_gap_for_single_run_equals_gap(gap in -1.0e6f64..1.0e6) {
            let normalized = normalized_gap_from_gaps(&[gap]).expect("single run normalized");
            prop_assert!((normalized - gap).abs() <= 1e-12);
        }
    }
}
