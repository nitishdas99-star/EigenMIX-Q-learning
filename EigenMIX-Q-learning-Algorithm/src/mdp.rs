use nalgebra::DMatrix;

use crate::core::{ActionMask, EigenMixError, Result, validate_q_and_mask};

pub trait RewardModel {
    fn reward(&self, state: usize, action: usize) -> f64;
}

pub fn greedy_action(q: &DMatrix<f64>, mask: &ActionMask, state: usize) -> Result<usize> {
    let _ = validate_q_and_mask(q, mask)?;
    if state >= q.nrows() {
        return Err(EigenMixError::DimensionMismatch);
    }

    let actions = mask.actions_for(state)?;
    let mut best_action = *actions.first().ok_or(EigenMixError::EmptyActionSet)?;
    let mut best_value = q[(state, best_action)];
    for &action in actions.iter().skip(1) {
        let value = q[(state, action)];
        if value > best_value || (value == best_value && action < best_action) {
            best_action = action;
            best_value = value;
        }
    }
    Ok(best_action)
}

pub fn greedy_policy(q: &DMatrix<f64>, mask: &ActionMask) -> Result<Vec<usize>> {
    let _ = validate_q_and_mask(q, mask)?;
    (0..q.nrows()).map(|s| greedy_action(q, mask, s)).collect()
}

pub fn standard_q_update_scalar(
    q_sa: f64,
    reward: f64,
    next_max: f64,
    alpha: f64,
    gamma: f64,
) -> Result<f64> {
    if !q_sa.is_finite() || !reward.is_finite() || !next_max.is_finite() {
        return Err(EigenMixError::NonFiniteInput);
    }
    let alpha_ok = (0.0..=1.0).contains(&alpha) && alpha > 0.0;
    let gamma_ok = (0.0..1.0).contains(&gamma);
    if !alpha_ok || !gamma_ok {
        return Err(EigenMixError::InvalidConfig);
    }

    let target = reward + gamma * next_max;
    let td_error = target - q_sa;
    Ok(q_sa + alpha * td_error)
}

#[allow(clippy::too_many_arguments)]
pub fn standard_q_update_at(
    q: &DMatrix<f64>,
    mask: &ActionMask,
    state: usize,
    action: usize,
    next_state: usize,
    reward: f64,
    alpha: f64,
    gamma: f64,
) -> Result<f64> {
    let _ = validate_q_and_mask(q, mask)?;
    if state >= q.nrows() || next_state >= q.nrows() || action >= q.ncols() {
        return Err(EigenMixError::DimensionMismatch);
    }
    if !mask.is_valid(state, action)? {
        return Err(EigenMixError::InvalidActionMask);
    }

    let next_actions = mask.actions_for(next_state)?;
    let next_max = next_actions
        .iter()
        .map(|&a| q[(next_state, a)])
        .fold(f64::NEG_INFINITY, f64::max);
    standard_q_update_scalar(q[(state, action)], reward, next_max, alpha, gamma)
}

#[cfg(test)]
mod tests {
    use nalgebra::DMatrix;

    use super::{
        ActionMask, EigenMixError, greedy_action, standard_q_update_at, standard_q_update_scalar,
    };

    #[test]
    fn greedy_selects_largest() {
        let q = DMatrix::from_row_slice(1, 3, &[1.0, 3.0, 2.0]);
        let mask = ActionMask::new(vec![vec![true, true, true]]).expect("mask");
        let a = greedy_action(&q, &mask, 0).expect("action");
        assert_eq!(a, 1);
    }

    #[test]
    fn greedy_ignores_invalid_action() {
        let q = DMatrix::from_row_slice(1, 3, &[1.0, 100.0, 2.0]);
        let mask = ActionMask::new(vec![vec![true, false, true]]).expect("mask");
        let a = greedy_action(&q, &mask, 0).expect("action");
        assert_eq!(a, 2);
    }

    #[test]
    fn greedy_tie_chooses_smallest() {
        let q = DMatrix::from_row_slice(1, 3, &[2.0, 2.0, 1.0]);
        let mask = ActionMask::new(vec![vec![true, true, true]]).expect("mask");
        let a = greedy_action(&q, &mask, 0).expect("action");
        assert_eq!(a, 0);
    }

    #[test]
    fn standard_update_hand_check() {
        let out = standard_q_update_scalar(1.0, 2.0, 4.0, 0.5, 0.9).expect("update");
        // target = 2 + 0.9*4 = 5.6, td = 4.6, updated = 1 + 0.5*4.6 = 3.3
        assert!((out - 3.3).abs() < 1e-12);
    }

    #[test]
    fn zero_alpha_rejected() {
        let out = standard_q_update_scalar(0.0, 1.0, 1.0, 0.0, 0.9);
        assert_eq!(out, Err(EigenMixError::InvalidConfig));
    }

    #[test]
    fn gamma_one_rejected() {
        let out = standard_q_update_scalar(0.0, 1.0, 1.0, 0.1, 1.0);
        assert_eq!(out, Err(EigenMixError::InvalidConfig));
    }

    #[test]
    fn invalid_state_errors() {
        let q = DMatrix::from_row_slice(1, 2, &[1.0, 2.0]);
        let mask = ActionMask::new(vec![vec![true, true]]).expect("mask");
        let out = standard_q_update_at(&q, &mask, 1, 0, 0, 1.0, 0.1, 0.9);
        assert_eq!(out, Err(EigenMixError::DimensionMismatch));
    }

    #[test]
    fn empty_action_state_errors() {
        let q = DMatrix::from_row_slice(1, 2, &[1.0, 2.0]);
        let mask = ActionMask {
            valid: vec![vec![false, false]],
        };
        let out = greedy_action(&q, &mask, 0);
        assert!(out.is_err());
    }
}
