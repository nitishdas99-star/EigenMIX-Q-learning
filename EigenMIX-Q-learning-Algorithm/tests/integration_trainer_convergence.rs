use eigenmix_qlearn::{
    ActionMask, EigenMixConfig, RewardModel, TransitionModel, train_eigenmix_qlearning,
};
use nalgebra::DMatrix;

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
fn trainer_converges_on_zero_reward_identity_covariance() {
    let q0 = DMatrix::zeros(2, 2);
    let observations = DMatrix::from_row_slice(2, 2, &[0.0, 1.0, 0.0, 1.0]);
    let mask = ActionMask::new(vec![vec![true, true], vec![true, true]]).expect("mask");
    let config = EigenMixConfig {
        max_iterations: 10,
        components: 1,
        ..EigenMixConfig::default()
    };

    let report = train_eigenmix_qlearning(
        &q0,
        &observations,
        &mask,
        &ZeroReward,
        &IdentityTransition,
        &config,
    )
    .expect("training should succeed");
    assert!(report.converged);
}
