use ndarray::array;
use tpn_losses::{PolicyLossMode, PredictionBatch, TpnConfig, TransitionBatch, compute_tpn_step};

#[test]
fn golden_batch_targets_and_losses_match_hand_values() {
    let config = TpnConfig {
        gamma: 0.9,
        policy_loss_mode: PolicyLossMode::MinimizeNegativeScore,
        ..TpnConfig::default()
    };

    let transitions = TransitionBatch {
        states: array![[1.0, 2.0], [3.0, 4.0]],
        actions: vec![0, 2],
        rewards: array![1.0, -1.0],
        next_states: array![[1.5, 2.5], [3.5, 4.5]],
        dones: vec![false, true],
    };

    let predictions = PredictionBatch {
        v_current: array![0.2, -0.4],
        v_next: array![0.3, 0.8],
        q_current_all: array![[2.0, 1.0, 0.0], [0.5, -0.5, 1.5]],
        q_next_all: array![[1.0, 2.0, 3.0], [-1.0, 1.0, 0.0]],
        pi_current_all: array![[0.2, 0.5, 0.3], [0.1, 0.2, 0.7]],
        pi_next_all: array![[0.4, 0.4, 0.2], [0.3, 0.3, 0.4]],
    };

    let out =
        compute_tpn_step(&config, &transitions, &predictions).expect("golden run should pass");

    for (actual, expected) in out.expected_q_current.iter().zip([0.9, 1.0]) {
        assert!((*actual - expected).abs() < 1e-12);
    }
    for (actual, expected) in out.expected_q_next.iter().zip([1.8, 0.0]) {
        assert!((*actual - expected).abs() < 1e-12);
    }
    for (actual, expected) in out.selected_q_current.iter().zip([2.0, 1.5]) {
        assert!((*actual - expected).abs() < 1e-12);
    }
    for (actual, expected) in out.targets.target_q.iter().zip([1.27, -1.0]) {
        assert!((*actual - expected).abs() < 1e-12);
    }
    for (actual, expected) in out.targets.target_v1.iter().zip([2.62, -1.0]) {
        assert!((*actual - expected).abs() < 1e-12);
    }
    for (actual, expected) in out.targets.target_v2.iter().zip([1.8, 0.0]) {
        assert!((*actual - expected).abs() < 1e-12);
    }

    assert!((out.losses.loss_q - 1.615).abs() < 1e-12);
    assert!((out.losses.loss_v1 - 1.51).abs() < 1e-12);
    assert!((out.losses.loss_v2 - 1.15).abs() < 1e-12);
    assert!((out.losses.loss_v - 2.66).abs() < 1e-12);
    assert!((out.losses.loss_p + 0.95).abs() < 1e-12);
    assert!((out.losses.loss_total - 3.325).abs() < 1e-12);
}
