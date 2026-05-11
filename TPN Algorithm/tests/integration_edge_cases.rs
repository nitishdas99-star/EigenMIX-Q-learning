use ndarray::array;
use tpn_losses::{
    PolicyLossMode, PredictionBatch, TpnConfig, TpnError, TransitionBatch, compute_tpn_step,
};

#[test]
fn edge_case_b1_d1_a1_gamma_zero() {
    let config = TpnConfig {
        gamma: 0.0,
        policy_loss_mode: PolicyLossMode::PaperLiteralScore,
        ..TpnConfig::default()
    };

    let transitions = TransitionBatch {
        states: array![[0.0]],
        actions: vec![0],
        rewards: array![2.5],
        next_states: array![[1.0]],
        dones: vec![false],
    };

    let predictions = PredictionBatch {
        v_current: array![1.0],
        v_next: array![9.9],
        q_current_all: array![[3.0]],
        q_next_all: array![[4.0]],
        pi_current_all: array![[1.0]],
        pi_next_all: array![[1.0]],
    };

    let out = compute_tpn_step(&config, &transitions, &predictions)
        .expect("edge-case step should succeed");

    assert_eq!(out.targets.target_q, array![2.5]);
    assert_eq!(out.targets.target_v1, array![2.5]);
    assert_eq!(out.targets.target_v2, array![4.0]);
}

#[test]
fn invalid_policy_row_sum_returns_expected_error() {
    let config = TpnConfig::default();
    let transitions = TransitionBatch {
        states: array![[1.0, 2.0]],
        actions: vec![0],
        rewards: array![0.0],
        next_states: array![[1.1, 2.1]],
        dones: vec![false],
    };

    let predictions = PredictionBatch {
        v_current: array![0.0],
        v_next: array![0.0],
        q_current_all: array![[1.0, 2.0]],
        q_next_all: array![[1.0, 2.0]],
        pi_current_all: array![[0.9, 0.9]],
        pi_next_all: array![[0.5, 0.5]],
    };

    let err = compute_tpn_step(&config, &transitions, &predictions)
        .expect_err("invalid policy must fail");
    assert!(matches!(err, TpnError::InvalidPolicyRowSum { .. }));
}

#[test]
fn invalid_action_index_returns_expected_error() {
    let config = TpnConfig::default();
    let transitions = TransitionBatch {
        states: array![[1.0, 2.0]],
        actions: vec![2],
        rewards: array![0.0],
        next_states: array![[1.1, 2.1]],
        dones: vec![false],
    };

    let predictions = PredictionBatch {
        v_current: array![0.0],
        v_next: array![0.0],
        q_current_all: array![[1.0, 2.0]],
        q_next_all: array![[1.0, 2.0]],
        pi_current_all: array![[0.5, 0.5]],
        pi_next_all: array![[0.5, 0.5]],
    };

    let err = compute_tpn_step(&config, &transitions, &predictions)
        .expect_err("invalid action must fail");
    assert!(matches!(err, TpnError::InvalidActionIndex { .. }));
}
