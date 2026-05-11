use rand::Rng;

use crate::core_types::{
    validate_action, ActionClass, ActionId, ActionLayout, ActiveTable, HetUpError, OptimalActions,
    StateId,
};
use crate::q_table::{ensure_compatible, QTable};

/// Argmax with deterministic tie-breaking (lowest index).
pub fn argmax_lowest_index(values: &[f64]) -> Result<ActionId, HetUpError> {
    if values.is_empty() {
        return Err(HetUpError::InvalidParameter);
    }
    if values.iter().any(|v| !v.is_finite()) {
        return Err(HetUpError::InvalidFloat);
    }
    let mut best_idx = 0usize;
    let mut best_val = values[0];
    for (idx, &value) in values.iter().enumerate().skip(1) {
        if value > best_val {
            best_val = value;
            best_idx = idx;
        }
    }
    Ok(best_idx)
}

/// Greedy action under average Q-estimate \hat{Q}(s,a) = (Q1 + Q2) / 2.
pub fn greedy_average_action(
    q1: &QTable,
    q2: &QTable,
    state: StateId,
) -> Result<ActionId, HetUpError> {
    let average_row = QTable::average_row(q1, q2, state)?;
    argmax_lowest_index(&average_row)
}

/// Epsilon-greedy action choice over average Q-estimate.
pub fn epsilon_greedy_action<R: Rng + ?Sized>(
    q1: &QTable,
    q2: &QTable,
    state: StateId,
    epsilon: f64,
    rng: &mut R,
) -> Result<ActionId, HetUpError> {
    ensure_compatible(q1, q2)?;
    if !epsilon.is_finite() {
        return Err(HetUpError::InvalidFloat);
    }
    if !(0.0..=1.0).contains(&epsilon) {
        return Err(HetUpError::InvalidParameter);
    }
    let n_actions = q1.n_actions(state)?;
    if rng.gen::<f64>() < epsilon {
        Ok(rng.gen_range(0..n_actions))
    } else {
        greedy_average_action(q1, q2, state)
    }
}

/// Choose active Q-table with P(Table1)=P(Table2)=0.5.
pub fn choose_active_table<R: Rng + ?Sized>(rng: &mut R) -> ActiveTable {
    if rng.gen::<f64>() <= 0.5 {
        ActiveTable::Table1
    } else {
        ActiveTable::Table2
    }
}

/// Classify a state-action as optimal/suboptimal under known optimal sets.
pub fn classify_action(
    optimal_actions: &OptimalActions,
    state: StateId,
    action: ActionId,
    layout: &ActionLayout,
) -> Result<ActionClass, HetUpError> {
    validate_action(layout, state, action)?;
    optimal_actions.validate(layout)?;
    match optimal_actions.is_optimal(state, action) {
        Some(true) => Ok(ActionClass::Optimal),
        Some(false) => Ok(ActionClass::Suboptimal),
        None => Err(HetUpError::InvalidState),
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    use super::*;
    use crate::core_types::{ActionLayout, OptimalActions};

    fn two_action_layout() -> ActionLayout {
        ActionLayout {
            actions_per_state: vec![2],
        }
    }

    #[test]
    fn argmax_hand_checkable() {
        let idx = argmax_lowest_index(&[-1.0, 3.5, 2.0]).expect("argmax");
        assert_eq!(idx, 1);
    }

    #[test]
    fn argmax_tie_chooses_lowest() {
        let idx = argmax_lowest_index(&[1.0, 2.0, 2.0, 0.0]).expect("argmax");
        assert_eq!(idx, 1);
    }

    #[test]
    fn argmax_rejects_empty() {
        assert!(matches!(
            argmax_lowest_index(&[]),
            Err(HetUpError::InvalidParameter)
        ));
    }

    #[test]
    fn greedy_average_uses_average_not_q1_only() {
        let layout = two_action_layout();
        let q1 = QTable::from_values(layout.clone(), vec![vec![10.0, 0.0]]).expect("q1");
        let q2 = QTable::from_values(layout, vec![vec![-100.0, 100.0]]).expect("q2");

        let avg0 = QTable::average_value(&q1, &q2, 0, 0).expect("avg0");
        let avg1 = QTable::average_value(&q1, &q2, 0, 1).expect("avg1");
        assert_abs_diff_eq!(avg0, -45.0, epsilon = 1e-12);
        assert_abs_diff_eq!(avg1, 50.0, epsilon = 1e-12);

        let greedy = greedy_average_action(&q1, &q2, 0).expect("greedy");
        assert_eq!(greedy, 1);
    }

    #[test]
    fn epsilon_zero_is_always_greedy() {
        let layout = two_action_layout();
        let q1 = QTable::from_values(layout.clone(), vec![vec![0.0, 1.0]]).expect("q1");
        let q2 = QTable::from_values(layout, vec![vec![0.0, 1.0]]).expect("q2");
        let mut rng = ChaCha8Rng::seed_from_u64(42);
        let action = epsilon_greedy_action(&q1, &q2, 0, 0.0, &mut rng).expect("epsilon greedy");
        assert_eq!(action, 1);
    }

    #[test]
    fn epsilon_one_explores_valid_range() {
        let layout = two_action_layout();
        let q1 = QTable::from_values(layout.clone(), vec![vec![9.0, -9.0]]).expect("q1");
        let q2 = QTable::from_values(layout, vec![vec![9.0, -9.0]]).expect("q2");
        let mut rng = ChaCha8Rng::seed_from_u64(7);

        let mut seen = [false; 2];
        for _ in 0..64 {
            let action = epsilon_greedy_action(&q1, &q2, 0, 1.0, &mut rng).expect("action");
            assert!(action < 2);
            seen[action] = true;
        }
        assert!(
            seen[0] && seen[1],
            "epsilon=1 should explore all actions over many draws"
        );
    }

    #[test]
    fn invalid_epsilon_errors() {
        let layout = two_action_layout();
        let q1 = QTable::from_values(layout.clone(), vec![vec![0.0, 1.0]]).expect("q1");
        let q2 = QTable::from_values(layout, vec![vec![0.0, 1.0]]).expect("q2");
        let mut rng = ChaCha8Rng::seed_from_u64(1);

        assert!(matches!(
            epsilon_greedy_action(&q1, &q2, 0, -0.01, &mut rng),
            Err(HetUpError::InvalidParameter)
        ));
        assert!(matches!(
            epsilon_greedy_action(&q1, &q2, 0, 1.01, &mut rng),
            Err(HetUpError::InvalidParameter)
        ));
        assert!(matches!(
            epsilon_greedy_action(&q1, &q2, 0, f64::NAN, &mut rng),
            Err(HetUpError::InvalidFloat)
        ));
    }

    #[test]
    fn classify_optimal_action() {
        let layout = ActionLayout {
            actions_per_state: vec![3],
        };
        let optimal_actions = OptimalActions {
            actions: vec![vec![1]],
        };
        let class =
            classify_action(&optimal_actions, 0, 1, &layout).expect("classify optimal action");
        assert_eq!(class, ActionClass::Optimal);
    }

    #[test]
    fn classify_suboptimal_action() {
        let layout = ActionLayout {
            actions_per_state: vec![3],
        };
        let optimal_actions = OptimalActions {
            actions: vec![vec![1]],
        };
        let class =
            classify_action(&optimal_actions, 0, 2, &layout).expect("classify suboptimal action");
        assert_eq!(class, ActionClass::Suboptimal);
    }

    #[test]
    fn reject_nan_argmax_score() {
        assert!(matches!(
            argmax_lowest_index(&[1.0, f64::NAN]),
            Err(HetUpError::InvalidFloat)
        ));
    }
}
