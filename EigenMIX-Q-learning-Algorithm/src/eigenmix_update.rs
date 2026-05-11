use nalgebra::{DMatrix, DVector};

use crate::core::{
    ActionMask, EigenCovariance, EigenMixConfig, EigenMixError, Result, validate_q_and_mask,
};
use crate::regularizer::{ConstraintReport, check_q_constraints, regularized_q_solution};

#[derive(Debug, Clone, Copy)]
pub struct LocalTransition {
    pub state: usize,
    pub action: usize,
    pub next_state: usize,
    pub reward: f64,
}

pub struct EigenMixStepInput<'a> {
    pub q_prev: &'a DMatrix<f64>,
    pub q_t: &'a DMatrix<f64>,
    pub action_mask: &'a ActionMask,
    pub sigma: &'a DMatrix<f64>,
    pub eigen: &'a EigenCovariance,
    pub state: usize,
    pub action: usize,
    pub next_state: usize,
    pub reward: f64,
    pub config: &'a EigenMixConfig,
}

pub struct EigenMixStepOutput {
    pub q_next: DMatrix<f64>,
    pub selected_next_action: usize,
    pub target: f64,
    pub td_error: f64,
    pub constraint: ConstraintReport,
}

fn eigen_a_matrix(eigen: &EigenCovariance) -> Result<DMatrix<f64>> {
    let p = eigen.raw_eigenvalues.len();
    if p == 0
        || eigen.eigenvectors.nrows() != p
        || eigen.eigenvectors.ncols() != p
        || eigen.normalized_eigenvalues.len() != p
    {
        return Err(EigenMixError::DimensionMismatch);
    }
    if !eigen.volume.is_finite() || eigen.volume <= 0.0 {
        return Err(EigenMixError::InvalidConfig);
    }
    if eigen
        .normalized_eigenvalues
        .iter()
        .any(|v| !v.is_finite() || *v <= 0.0)
        || eigen
            .raw_eigenvalues
            .iter()
            .any(|v| !v.is_finite() || *v <= 0.0)
    {
        return Err(EigenMixError::InvalidConfig);
    }

    Ok(DMatrix::from_diagonal(&DVector::from_iterator(
        p,
        eigen.normalized_eigenvalues.iter().copied(),
    )))
}

pub fn transformed_action_scores(
    q_t: &DMatrix<f64>,
    eigen: &EigenCovariance,
) -> Result<DMatrix<f64>> {
    let p = eigen.raw_eigenvalues.len();
    if q_t.nrows() != p {
        return Err(EigenMixError::DimensionMismatch);
    }
    let a = eigen_a_matrix(eigen)?;
    Ok(a * eigen.eigenvectors.transpose() * q_t)
}

pub fn transformed_next_values(
    q_t: &DMatrix<f64>,
    eigen: &EigenCovariance,
) -> Result<DMatrix<f64>> {
    let p = eigen.raw_eigenvalues.len();
    if q_t.nrows() != p {
        return Err(EigenMixError::DimensionMismatch);
    }
    Ok(eigen.volume * &eigen.eigenvectors * q_t)
}

pub fn eigenmix_update_one(input: EigenMixStepInput<'_>) -> Result<EigenMixStepOutput> {
    input.config.validate()?;
    let _ = validate_q_and_mask(input.q_t, input.action_mask)?;
    let _ = validate_q_and_mask(input.q_prev, input.action_mask)?;
    if input.q_prev.shape() != input.q_t.shape() {
        return Err(EigenMixError::DimensionMismatch);
    }
    if input.state >= input.q_t.nrows()
        || input.next_state >= input.q_t.nrows()
        || input.action >= input.q_t.ncols()
    {
        return Err(EigenMixError::DimensionMismatch);
    }
    if !input.reward.is_finite() {
        return Err(EigenMixError::NonFiniteInput);
    }
    if !input.action_mask.is_valid(input.state, input.action)? {
        return Err(EigenMixError::InvalidActionMask);
    }

    let mix_prev = input.config.target_mix_prev;
    let score_t = transformed_action_scores(input.q_t, input.eigen)?;
    let score_prev = transformed_action_scores(input.q_prev, input.eigen)?;
    let valid_actions = input.action_mask.actions_for(input.next_state)?;
    let mut selected_next_action = *valid_actions.first().ok_or(EigenMixError::EmptyActionSet)?;
    let mut best_score = (1.0 - mix_prev) * score_t[(input.next_state, selected_next_action)]
        + mix_prev * score_prev[(input.next_state, selected_next_action)];
    for &candidate in valid_actions.iter().skip(1) {
        let value = (1.0 - mix_prev) * score_t[(input.next_state, candidate)]
            + mix_prev * score_prev[(input.next_state, candidate)];
        if value > best_score || (value == best_score && candidate < selected_next_action) {
            best_score = value;
            selected_next_action = candidate;
        }
    }

    let value_t = transformed_next_values(input.q_t, input.eigen)?;
    let value_prev = transformed_next_values(input.q_prev, input.eigen)?;
    let next_t = value_t[(input.next_state, selected_next_action)];
    let next_prev = value_prev[(input.next_state, selected_next_action)];
    let mixed_next = (1.0 - mix_prev) * next_t + mix_prev * next_prev;
    let clipped_next = mixed_next.min(next_t.min(next_prev));

    // Policy-invariant potential-style step cost hook.
    let shaped_reward = input.reward - input.config.step_penalty;
    let target = shaped_reward + input.config.gamma * clipped_next;
    let q_old = input.q_t[(input.state, input.action)];
    let raw_td_error = target - q_old;
    let td_error = if input.config.td_clip > 0.0 {
        raw_td_error.clamp(-input.config.td_clip, input.config.td_clip)
    } else {
        raw_td_error
    };
    let q_base_sa = q_old + input.config.alpha * td_error;

    let mut q_base = input.q_t.clone();
    q_base[(input.state, input.action)] = q_base_sa;

    let q_reg = regularized_q_solution(
        &q_base,
        input.sigma,
        input.config.lambda_reg,
        input.config.tolerance,
    )?;
    let q_next = q_reg + (input.q_t - input.q_prev) * input.config.beta;

    let constraint = check_q_constraints(
        &q_next,
        input.sigma,
        input.config.constraint_c,
        input.config.tolerance,
    )?;

    Ok(EigenMixStepOutput {
        q_next,
        selected_next_action,
        target,
        td_error,
        constraint,
    })
}

// Compatibility wrapper for existing trainer flow.
pub fn eigenmix_q_update_step(
    q_t: &DMatrix<f64>,
    q_t_minus_1: Option<&DMatrix<f64>>,
    transition: LocalTransition,
    action_mask: &ActionMask,
    covariance: &DMatrix<f64>,
    eigen: &EigenCovariance,
    config: &EigenMixConfig,
) -> Result<DMatrix<f64>> {
    let q_prev = q_t_minus_1.unwrap_or(q_t);
    let out = eigenmix_update_one(EigenMixStepInput {
        q_prev,
        q_t,
        action_mask,
        sigma: covariance,
        eigen,
        state: transition.state,
        action: transition.action,
        next_state: transition.next_state,
        reward: transition.reward,
        config,
    })?;
    Ok(out.q_next)
}

#[cfg(test)]
mod tests {
    use nalgebra::{DMatrix, DVector};

    use super::{EigenMixStepInput, eigenmix_update_one, transformed_action_scores};
    use crate::core::{ActionMask, EigenCovariance, EigenMixConfig};

    #[test]
    fn transformed_scores_shape() {
        let q = DMatrix::from_row_slice(2, 2, &[1.0, 2.0, 3.0, 4.0]);
        let eigen = EigenCovariance {
            volume: 1.0,
            eigenvectors: DMatrix::identity(2, 2),
            normalized_eigenvalues: DVector::from_vec(vec![1.0, 1.0]),
            raw_eigenvalues: DVector::from_vec(vec![1.0, 1.0]),
        };
        let s = transformed_action_scores(&q, &eigen).expect("scores");
        assert_eq!(s.shape(), (2, 2));
    }

    #[test]
    fn eigenmix_one_step_runs() {
        let q_prev = DMatrix::zeros(2, 2);
        let q_t = DMatrix::zeros(2, 2);
        let mask = ActionMask::new(vec![vec![true, true], vec![true, true]]).expect("mask");
        let sigma = DMatrix::identity(2, 2);
        let eigen = EigenCovariance {
            volume: 1.0,
            eigenvectors: DMatrix::identity(2, 2),
            normalized_eigenvalues: DVector::from_vec(vec![1.0, 1.0]),
            raw_eigenvalues: DVector::from_vec(vec![1.0, 1.0]),
        };
        let config = EigenMixConfig::default();

        let out = eigenmix_update_one(EigenMixStepInput {
            q_prev: &q_prev,
            q_t: &q_t,
            action_mask: &mask,
            sigma: &sigma,
            eigen: &eigen,
            state: 0,
            action: 0,
            next_state: 1,
            reward: 1.0,
            config: &config,
        })
        .expect("step");
        assert_eq!(out.q_next.shape(), (2, 2));
    }

    #[test]
    fn step_penalty_reduces_target_update() {
        let q_prev = DMatrix::zeros(2, 2);
        let q_t = DMatrix::zeros(2, 2);
        let mask = ActionMask::new(vec![vec![true, true], vec![true, true]]).expect("mask");
        let sigma = DMatrix::identity(2, 2);
        let eigen = EigenCovariance {
            volume: 1.0,
            eigenvectors: DMatrix::identity(2, 2),
            normalized_eigenvalues: DVector::from_vec(vec![1.0, 1.0]),
            raw_eigenvalues: DVector::from_vec(vec![1.0, 1.0]),
        };
        let config = EigenMixConfig {
            alpha: 1.0,
            beta: 0.0,
            gamma: 0.0,
            lambda_reg: 0.0,
            step_penalty: 0.25,
            td_clip: 0.0,
            ..EigenMixConfig::default()
        };

        let out = eigenmix_update_one(EigenMixStepInput {
            q_prev: &q_prev,
            q_t: &q_t,
            action_mask: &mask,
            sigma: &sigma,
            eigen: &eigen,
            state: 0,
            action: 0,
            next_state: 1,
            reward: 1.0,
            config: &config,
        })
        .expect("step");

        assert!((out.q_next[(0, 0)] - 0.75).abs() < 1e-12);
    }

    #[test]
    fn td_clip_limits_update_magnitude() {
        let q_prev = DMatrix::zeros(2, 2);
        let q_t = DMatrix::zeros(2, 2);
        let mask = ActionMask::new(vec![vec![true, true], vec![true, true]]).expect("mask");
        let sigma = DMatrix::identity(2, 2);
        let eigen = EigenCovariance {
            volume: 1.0,
            eigenvectors: DMatrix::identity(2, 2),
            normalized_eigenvalues: DVector::from_vec(vec![1.0, 1.0]),
            raw_eigenvalues: DVector::from_vec(vec![1.0, 1.0]),
        };
        let config = EigenMixConfig {
            alpha: 1.0,
            beta: 0.0,
            gamma: 0.0,
            lambda_reg: 0.0,
            td_clip: 0.1,
            ..EigenMixConfig::default()
        };

        let out = eigenmix_update_one(EigenMixStepInput {
            q_prev: &q_prev,
            q_t: &q_t,
            action_mask: &mask,
            sigma: &sigma,
            eigen: &eigen,
            state: 0,
            action: 0,
            next_state: 1,
            reward: 1.0,
            config: &config,
        })
        .expect("step");

        assert!((out.q_next[(0, 0)] - 0.1).abs() < 1e-12);
    }
}
