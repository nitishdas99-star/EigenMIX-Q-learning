use nalgebra::{DMatrix, DVector};

use crate::core::{
    ActionMask, EigenCovariance, EigenMixConfig, EigenMixError, Result, TmixParams, TrainingReport,
    validate_observations, validate_q_and_mask,
};
use crate::eigen::decompose_all;
use crate::eigenmix_update::{EigenMixStepInput, eigenmix_update_one};
use crate::linalg::frobenius_squared;
use crate::mdp::{RewardModel, greedy_policy};
use crate::tmix::{tmix_estep, update_covariances, update_means, update_weights};

pub trait TransitionModel {
    fn next_state(&self, state: usize, action: usize) -> usize;
}

pub fn initialize_tmix_params(p: usize, g: usize, nu_default: f64) -> Result<TmixParams> {
    if p == 0 || g == 0 || !nu_default.is_finite() || nu_default <= 0.0 {
        return Err(EigenMixError::InvalidConfig);
    }

    let weights = DVector::from_element(g, 1.0 / (g as f64));
    let mus = vec![DVector::zeros(p); g];
    let sigmas = vec![DMatrix::identity(p, p); g];
    let nus = DVector::from_element(g, nu_default);

    Ok(TmixParams {
        weights,
        mus,
        sigmas,
        nus,
    })
}

pub fn q_delta_squared(q_next: &DMatrix<f64>, q_t: &DMatrix<f64>) -> Result<f64> {
    if q_next.shape() != q_t.shape() {
        return Err(EigenMixError::DimensionMismatch);
    }
    frobenius_squared(&(q_next - q_t))
}

pub fn eigen_volume_delta(
    previous: &[EigenCovariance],
    current: &[EigenCovariance],
) -> Result<f64> {
    if previous.len() != current.len() || previous.is_empty() {
        return Err(EigenMixError::DimensionMismatch);
    }
    let mut max_delta = 0.0_f64;
    for (a, b) in previous.iter().zip(current.iter()) {
        if !a.volume.is_finite() || !b.volume.is_finite() {
            return Err(EigenMixError::NonFiniteInput);
        }
        max_delta = max_delta.max((a.volume - b.volume).abs());
    }
    Ok(max_delta)
}

fn active_component(weights: &DVector<f64>) -> Result<usize> {
    if weights.is_empty() {
        return Err(EigenMixError::DimensionMismatch);
    }
    let mut idx = 0usize;
    let mut best = weights[0];
    for i in 1..weights.len() {
        let w = weights[i];
        if w > best || (w == best && i < idx) {
            best = w;
            idx = i;
        }
    }
    Ok(idx)
}

pub fn train_eigenmix_qlearning(
    initial_q: &DMatrix<f64>,
    observations: &DMatrix<f64>,
    action_mask: &ActionMask,
    reward: &dyn RewardModel,
    transition: &dyn TransitionModel,
    config: &EigenMixConfig,
) -> Result<TrainingReport> {
    config.validate()?;
    let dims = validate_q_and_mask(initial_q, action_mask)?;
    validate_observations(observations)?;
    if observations.nrows() != dims.states {
        return Err(EigenMixError::DimensionMismatch);
    }

    let mut tmix = initialize_tmix_params(dims.states, config.components, 10.0)?;
    let mut q_prev = initial_q.clone();
    let mut q_t = initial_q.clone();
    let mut previous_eigs: Option<Vec<EigenCovariance>> = None;

    let mut converged = false;
    let mut final_q_delta = f64::INFINITY;
    let mut final_eigen_delta = f64::INFINITY;
    let mut used_iterations = 0usize;
    let mut log_likelihood_history = Vec::with_capacity(config.max_iterations);

    for iteration in 0..config.max_iterations {
        let estep = tmix_estep(observations, &tmix, config.tolerance)?;
        log_likelihood_history.push(estep.log_likelihood);
        tmix.weights = update_weights(&estep.responsibilities)?;
        tmix.mus = update_means(observations, &estep.responsibilities, &estep.tau)?;
        tmix.sigmas = update_covariances(
            observations,
            &tmix.mus,
            &estep.responsibilities,
            Some(&estep.tau),
            config.lambda_pd,
        )?;

        let eigs = decompose_all(&tmix.sigmas, config.tolerance)?;
        let active = active_component(&tmix.weights)?;

        let mut q_next = q_t.clone();
        for state in 0..dims.states {
            for action in action_mask.valid_actions(state)? {
                let next_state = transition.next_state(state, action).min(dims.states - 1);
                let out = eigenmix_update_one(EigenMixStepInput {
                    q_prev: &q_prev,
                    q_t: &q_next,
                    action_mask,
                    sigma: &tmix.sigmas[active],
                    eigen: &eigs[active],
                    state,
                    action,
                    next_state,
                    reward: reward.reward(state, action),
                    config,
                })?;
                q_next = out.q_next;
            }
        }

        final_q_delta = q_delta_squared(&q_next, &q_t)?;
        final_eigen_delta = if let Some(prev) = &previous_eigs {
            eigen_volume_delta(prev, &eigs)?
        } else {
            f64::INFINITY
        };

        q_prev = q_t;
        q_t = q_next;
        previous_eigs = Some(eigs);
        used_iterations = iteration + 1;

        if final_q_delta <= config.epsilon_q && final_eigen_delta <= config.epsilon_lambda {
            converged = true;
            break;
        }
    }

    let policy = greedy_policy(&q_t, action_mask)?;
    Ok(TrainingReport {
        q: q_t,
        policy,
        iterations: used_iterations,
        converged,
        final_q_delta,
        final_eigen_delta,
        log_likelihood_history,
    })
}

#[cfg(test)]
mod tests {
    use nalgebra::DMatrix;

    use super::{
        TransitionModel, eigen_volume_delta, initialize_tmix_params, q_delta_squared,
        train_eigenmix_qlearning,
    };
    use crate::core::{ActionMask, EigenCovariance, EigenMixConfig};
    use crate::mdp::RewardModel;

    struct ZeroReward;
    impl RewardModel for ZeroReward {
        fn reward(&self, _state: usize, _action: usize) -> f64 {
            0.0
        }
    }

    struct IdentityTransition;
    impl TransitionModel for IdentityTransition {
        fn next_state(&self, state: usize, _action: usize) -> usize {
            state
        }
    }

    #[test]
    fn initialize_tmix_shapes() {
        let p = 3;
        let g = 2;
        let params = initialize_tmix_params(p, g, 10.0).expect("init");
        assert_eq!(params.weights.len(), g);
        assert_eq!(params.mus.len(), g);
        assert_eq!(params.sigmas.len(), g);
        assert_eq!(params.nus.len(), g);
        assert!(params.mus.iter().all(|mu| mu.len() == p));
        assert!(
            params
                .sigmas
                .iter()
                .all(|s| s.nrows() == p && s.ncols() == p)
        );
    }

    #[test]
    fn initialize_tmix_weights_uniform() {
        let params = initialize_tmix_params(2, 4, 10.0).expect("init");
        for w in params.weights.iter() {
            assert!((*w - 0.25).abs() < 1e-12);
        }
    }

    #[test]
    fn q_delta_zero_for_equal_matrices() {
        let q = DMatrix::from_row_slice(2, 2, &[1.0, 2.0, 3.0, 4.0]);
        let d = q_delta_squared(&q, &q).expect("delta");
        assert!((d - 0.0).abs() < 1e-12);
    }

    #[test]
    fn q_delta_hand_check() {
        let a = DMatrix::from_row_slice(2, 2, &[1.0, 2.0, 3.0, 4.0]);
        let b = DMatrix::from_row_slice(2, 2, &[0.0, 0.0, 0.0, 0.0]);
        let d = q_delta_squared(&a, &b).expect("delta");
        assert!((d - 30.0).abs() < 1e-12);
    }

    #[test]
    fn eigen_volume_delta_hand_check() {
        let e1 = EigenCovariance {
            volume: 2.0,
            eigenvectors: DMatrix::identity(1, 1),
            normalized_eigenvalues: nalgebra::DVector::from_vec(vec![1.0]),
            raw_eigenvalues: nalgebra::DVector::from_vec(vec![2.0]),
        };
        let e2 = EigenCovariance {
            volume: 5.0,
            eigenvectors: DMatrix::identity(1, 1),
            normalized_eigenvalues: nalgebra::DVector::from_vec(vec![1.0]),
            raw_eigenvalues: nalgebra::DVector::from_vec(vec![5.0]),
        };
        let d = eigen_volume_delta(&[e1], &[e2]).expect("delta");
        assert!((d - 3.0).abs() < 1e-12);
    }

    #[test]
    fn zero_reward_zero_q_converges() {
        let q0 = DMatrix::zeros(2, 2);
        let observations = DMatrix::from_row_slice(2, 2, &[0.0, 1.0, 0.0, 1.0]);
        let mask = ActionMask::new(vec![vec![true, true], vec![true, true]]).expect("mask");
        let cfg = EigenMixConfig {
            max_iterations: 20,
            components: 1,
            ..EigenMixConfig::default()
        };
        let report = train_eigenmix_qlearning(
            &q0,
            &observations,
            &mask,
            &ZeroReward,
            &IdentityTransition,
            &cfg,
        )
        .expect("train");
        assert!(report.converged);
    }

    #[test]
    fn deterministic_two_runs_equal() {
        let q0 = DMatrix::zeros(2, 2);
        let observations = DMatrix::from_row_slice(2, 3, &[0.0, 1.0, 0.5, 0.0, 1.0, 0.5]);
        let mask = ActionMask::new(vec![vec![true, true], vec![true, true]]).expect("mask");
        let cfg = EigenMixConfig {
            max_iterations: 8,
            components: 1,
            ..EigenMixConfig::default()
        };
        let a = train_eigenmix_qlearning(
            &q0,
            &observations,
            &mask,
            &ZeroReward,
            &IdentityTransition,
            &cfg,
        )
        .expect("a");
        let b = train_eigenmix_qlearning(
            &q0,
            &observations,
            &mask,
            &ZeroReward,
            &IdentityTransition,
            &cfg,
        )
        .expect("b");
        assert_eq!(a.q, b.q);
        assert_eq!(a.policy, b.policy);
    }

    #[test]
    fn invalid_observation_dim_errors() {
        let q0 = DMatrix::zeros(3, 2);
        let observations = DMatrix::zeros(2, 4);
        let mask = ActionMask::new(vec![vec![true, true], vec![true, true], vec![true, true]])
            .expect("mask");
        let cfg = EigenMixConfig::default();
        let err = train_eigenmix_qlearning(
            &q0,
            &observations,
            &mask,
            &ZeroReward,
            &IdentityTransition,
            &cfg,
        )
        .expect_err("must fail");
        assert_eq!(err, crate::core::EigenMixError::DimensionMismatch);
    }
}
