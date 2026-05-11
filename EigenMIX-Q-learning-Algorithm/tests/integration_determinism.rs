use eigenmix_qlearn::eigen::decompose_covariance;
use eigenmix_qlearn::{
    ActionMask, EigenMixConfig, RewardModel, TransitionModel, train_eigenmix_qlearning,
};
use nalgebra::DMatrix;

struct SimpleReward;

impl RewardModel for SimpleReward {
    fn reward(&self, state: usize, action: usize) -> f64 {
        if state == action { 1.0 } else { 0.0 }
    }
}

struct WrapTransition;

impl TransitionModel for WrapTransition {
    fn next_state(&self, state: usize, action: usize) -> usize {
        (state + action) % 2
    }
}

#[test]
fn deterministic_repeated_runs_match() {
    let q0 = DMatrix::zeros(2, 2);
    let observations = DMatrix::from_row_slice(2, 3, &[0.0, 1.0, 0.5, 0.0, 1.0, 0.5]);
    let mask = ActionMask::new(vec![vec![true, true], vec![true, true]]).expect("mask");
    let config = EigenMixConfig {
        max_iterations: 8,
        components: 1,
        ..EigenMixConfig::default()
    };

    let a = train_eigenmix_qlearning(
        &q0,
        &observations,
        &mask,
        &SimpleReward,
        &WrapTransition,
        &config,
    )
    .expect("first run");
    let b = train_eigenmix_qlearning(
        &q0,
        &observations,
        &mask,
        &SimpleReward,
        &WrapTransition,
        &config,
    )
    .expect("second run");
    assert_eq!(a.policy, b.policy);
    assert_eq!(a.q, b.q);
}

#[test]
fn invalid_action_mask_fails() {
    let mask = ActionMask::new(vec![vec![], vec![true]]);
    assert!(mask.is_err());
}

#[test]
fn non_spd_covariance_fails() {
    let bad = DMatrix::from_row_slice(2, 2, &[1.0, 2.0, 2.0, 1.0]);
    let result = decompose_covariance(&bad, 1e-10);
    assert!(result.is_err());
}
