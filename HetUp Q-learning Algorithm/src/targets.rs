use crate::action_policy::argmax_lowest_index;
use crate::core_types::{validate_transition, ActiveTable, HetUpError, TargetKind, Transition};
use crate::q_table::{ensure_compatible, QTable};

fn validate_gamma(gamma: f64) -> Result<(), HetUpError> {
    if !gamma.is_finite() {
        return Err(HetUpError::InvalidFloat);
    }
    if !(0.0..=1.0).contains(&gamma) {
        return Err(HetUpError::InvalidParameter);
    }
    Ok(())
}

fn compute_bootstrap(
    active: ActiveTable,
    q1: &QTable,
    q2: &QTable,
    next_state: usize,
    cross_table: bool,
) -> Result<f64, HetUpError> {
    let (selector_table, evaluator_table) = match (active, cross_table) {
        (ActiveTable::Table1, false) => (q1, q1),
        (ActiveTable::Table2, false) => (q2, q2),
        (ActiveTable::Table1, true) => (q1, q2),
        (ActiveTable::Table2, true) => (q2, q1),
    };
    let greedy_action = argmax_lowest_index(selector_table.row(next_state)?)?;
    evaluator_table.get(next_state, greedy_action)
}

/// Overestimating target (same-table bootstrap).
pub fn overestimate_target(
    active: ActiveTable,
    q1: &QTable,
    q2: &QTable,
    transition: Transition,
    gamma: f64,
) -> Result<f64, HetUpError> {
    ensure_compatible(q1, q2)?;
    validate_gamma(gamma)?;
    validate_transition(q1.layout(), &transition)?;
    if transition.done {
        return Ok(transition.reward);
    }
    let bootstrap = compute_bootstrap(active, q1, q2, transition.next_state, false)?;
    let target = transition.reward + gamma * bootstrap;
    if !target.is_finite() {
        return Err(HetUpError::InvalidFloat);
    }
    Ok(target)
}

/// Underestimating target (cross-table bootstrap).
pub fn underestimate_target(
    active: ActiveTable,
    q1: &QTable,
    q2: &QTable,
    transition: Transition,
    gamma: f64,
) -> Result<f64, HetUpError> {
    ensure_compatible(q1, q2)?;
    validate_gamma(gamma)?;
    validate_transition(q1.layout(), &transition)?;
    if transition.done {
        return Ok(transition.reward);
    }
    let bootstrap = compute_bootstrap(active, q1, q2, transition.next_state, true)?;
    let target = transition.reward + gamma * bootstrap;
    if !target.is_finite() {
        return Err(HetUpError::InvalidFloat);
    }
    Ok(target)
}

/// One-step scalar TD update.
pub fn apply_scalar_update(old_value: f64, target: f64, alpha: f64) -> Result<f64, HetUpError> {
    if !old_value.is_finite() {
        return Err(HetUpError::InvalidFloat);
    }
    if !target.is_finite() {
        return Err(HetUpError::InvalidFloat);
    }
    if !alpha.is_finite() {
        return Err(HetUpError::InvalidFloat);
    }
    if !((0.0..=1.0).contains(&alpha) && alpha > 0.0) {
        return Err(HetUpError::InvalidParameter);
    }
    let updated = old_value + alpha * (target - old_value);
    if !updated.is_finite() {
        return Err(HetUpError::InvalidFloat);
    }
    Ok(updated)
}

/// Dispatch target computation by target kind.
pub fn compute_target(
    kind: TargetKind,
    active: ActiveTable,
    q1: &QTable,
    q2: &QTable,
    transition: Transition,
    gamma: f64,
) -> Result<f64, HetUpError> {
    match kind {
        TargetKind::Overestimate => overestimate_target(active, q1, q2, transition, gamma),
        TargetKind::Underestimate => underestimate_target(active, q1, q2, transition, gamma),
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;

    use super::*;
    use crate::core_types::ActionLayout;

    fn layout_2x2() -> ActionLayout {
        ActionLayout {
            actions_per_state: vec![2, 2],
        }
    }

    fn transition_nonterminal() -> Transition {
        Transition {
            state: 0,
            action: 1,
            reward: 2.0,
            next_state: 1,
            done: false,
        }
    }

    #[test]
    fn overestimate_target_table1_hand_checkable() {
        let q1 =
            QTable::from_values(layout_2x2(), vec![vec![0.0, 0.0], vec![1.0, 4.0]]).expect("q1");
        let q2 =
            QTable::from_values(layout_2x2(), vec![vec![0.0, 0.0], vec![10.0, 20.0]]).expect("q2");
        let target =
            overestimate_target(ActiveTable::Table1, &q1, &q2, transition_nonterminal(), 0.5)
                .expect("target");
        assert_abs_diff_eq!(target, 4.0, epsilon = 1e-12);
    }

    #[test]
    fn overestimate_target_table2_hand_checkable() {
        let q1 =
            QTable::from_values(layout_2x2(), vec![vec![0.0, 0.0], vec![100.0, 1.0]]).expect("q1");
        let q2 =
            QTable::from_values(layout_2x2(), vec![vec![0.0, 0.0], vec![3.0, 5.0]]).expect("q2");
        let target =
            overestimate_target(ActiveTable::Table2, &q1, &q2, transition_nonterminal(), 0.5)
                .expect("target");
        assert_abs_diff_eq!(target, 4.5, epsilon = 1e-12);
    }

    #[test]
    fn underestimate_target_table1_crosses_to_q2() {
        let q1 =
            QTable::from_values(layout_2x2(), vec![vec![0.0, 0.0], vec![1.0, 4.0]]).expect("q1");
        let q2 =
            QTable::from_values(layout_2x2(), vec![vec![0.0, 0.0], vec![7.0, 9.0]]).expect("q2");
        let target =
            underestimate_target(ActiveTable::Table1, &q1, &q2, transition_nonterminal(), 0.5)
                .expect("target");
        // Argmax from q1 at next_state=1 is action 1; evaluator must be q2[action 1]=9.
        assert_abs_diff_eq!(target, 6.5, epsilon = 1e-12);
    }

    #[test]
    fn underestimate_target_table2_crosses_to_q1() {
        let q1 =
            QTable::from_values(layout_2x2(), vec![vec![0.0, 0.0], vec![8.0, 2.0]]).expect("q1");
        let q2 =
            QTable::from_values(layout_2x2(), vec![vec![0.0, 0.0], vec![1.0, 5.0]]).expect("q2");
        let target =
            underestimate_target(ActiveTable::Table2, &q1, &q2, transition_nonterminal(), 0.5)
                .expect("target");
        // Argmax from q2 at next_state=1 is action 1; evaluator must be q1[action 1]=2.
        assert_abs_diff_eq!(target, 3.0, epsilon = 1e-12);
    }

    #[test]
    fn terminal_target_ignores_bootstrap() {
        let q1 = QTable::zeros(layout_2x2()).expect("q1");
        let q2 = QTable::zeros(layout_2x2()).expect("q2");
        let t = Transition {
            state: 0,
            action: 1,
            reward: 3.5,
            next_state: 99,
            done: true,
        };
        let target = overestimate_target(ActiveTable::Table1, &q1, &q2, t, 0.9).expect("target");
        assert_eq!(target, 3.5);
    }

    #[test]
    fn scalar_update_hand_checkable() {
        let updated = apply_scalar_update(1.0, 3.0, 0.25).expect("updated");
        assert_abs_diff_eq!(updated, 1.5, epsilon = 1e-12);
    }

    #[test]
    fn dimension_mismatch_errors() {
        let layout_a = ActionLayout {
            actions_per_state: vec![2, 2],
        };
        let layout_b = ActionLayout {
            actions_per_state: vec![2, 3],
        };
        let q1 = QTable::zeros(layout_a).expect("q1");
        let q2 = QTable::zeros(layout_b).expect("q2");
        let transition = transition_nonterminal();
        assert!(matches!(
            overestimate_target(ActiveTable::Table1, &q1, &q2, transition, 0.9),
            Err(HetUpError::DimensionMismatch)
        ));
        assert!(matches!(
            underestimate_target(ActiveTable::Table2, &q1, &q2, transition, 0.9),
            Err(HetUpError::DimensionMismatch)
        ));
    }

    #[test]
    fn invalid_next_state_errors_when_nonterminal() {
        let q1 = QTable::zeros(layout_2x2()).expect("q1");
        let q2 = QTable::zeros(layout_2x2()).expect("q2");
        let transition = Transition {
            state: 0,
            action: 0,
            reward: 1.0,
            next_state: 99,
            done: false,
        };
        assert!(matches!(
            overestimate_target(ActiveTable::Table1, &q1, &q2, transition, 0.9),
            Err(HetUpError::InvalidState)
        ));
        assert!(matches!(
            underestimate_target(ActiveTable::Table2, &q1, &q2, transition, 0.9),
            Err(HetUpError::InvalidState)
        ));
    }

    #[test]
    fn numeric_stability_large_values() {
        let large = 1.0e300;
        let q1 = QTable::from_values(layout_2x2(), vec![vec![0.0, 0.0], vec![large, large]])
            .expect("q1");
        let q2 = QTable::from_values(layout_2x2(), vec![vec![0.0, 0.0], vec![large, large]])
            .expect("q2");
        let transition = Transition {
            state: 0,
            action: 0,
            reward: large,
            next_state: 1,
            done: false,
        };
        let target = overestimate_target(ActiveTable::Table1, &q1, &q2, transition, 0.5)
            .expect("large target");
        assert!(target.is_finite());
        assert_abs_diff_eq!(target, 1.5e300, epsilon = 1e288);
    }

    #[test]
    fn reject_nonfinite_target() {
        assert!(matches!(
            apply_scalar_update(1.0, f64::NAN, 0.5),
            Err(HetUpError::InvalidFloat)
        ));
        assert!(matches!(
            apply_scalar_update(1.0, f64::INFINITY, 0.5),
            Err(HetUpError::InvalidFloat)
        ));
    }
}
