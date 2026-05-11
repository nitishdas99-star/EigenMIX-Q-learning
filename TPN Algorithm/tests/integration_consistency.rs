use ndarray::array;
use tpn_losses::{
    PolicyLossMode, PredictionBatch, TpnConfig, TransitionBatch, compute_expected_q_batch,
    compute_tpn_losses_from_parts, compute_tpn_step, compute_tpn_targets, gather_selected_q,
};

#[test]
fn manual_module_chain_matches_compute_tpn_step() {
    let config = TpnConfig {
        gamma: 0.95,
        policy_loss_mode: PolicyLossMode::PaperLiteralScore,
        ..TpnConfig::default()
    };

    let transitions = TransitionBatch {
        states: array![[0.0, 1.0], [2.0, 3.0], [4.0, 5.0]],
        actions: vec![1, 0, 1],
        rewards: array![1.0, 0.0, -1.0],
        next_states: array![[0.2, 1.2], [2.2, 3.2], [4.2, 5.2]],
        dones: vec![false, false, true],
    };

    let predictions = PredictionBatch {
        v_current: array![0.1, 0.2, 0.3],
        v_next: array![0.4, 0.5, 0.6],
        q_current_all: array![[0.5, 1.5], [1.0, 2.0], [1.5, 2.5]],
        q_next_all: array![[1.0, 2.0], [1.5, 2.5], [2.0, 3.0]],
        pi_current_all: array![[0.3, 0.7], [0.4, 0.6], [0.8, 0.2]],
        pi_next_all: array![[0.6, 0.4], [0.5, 0.5], [0.25, 0.75]],
    };

    let expected_q_current = compute_expected_q_batch(
        &predictions.pi_current_all,
        &predictions.q_current_all,
        config.policy_sum_tolerance,
    )
    .expect("expected q current");
    let expected_q_next = compute_expected_q_batch(
        &predictions.pi_next_all,
        &predictions.q_next_all,
        config.policy_sum_tolerance,
    )
    .expect("expected q next");
    let selected_q_current =
        gather_selected_q(&predictions.q_current_all, &transitions.actions).expect("selected q");
    let targets = compute_tpn_targets(
        &config,
        &transitions.rewards,
        &transitions.dones,
        &predictions.v_next,
        &expected_q_next,
    )
    .expect("targets");
    let losses = compute_tpn_losses_from_parts(
        &config,
        &predictions.v_current,
        &predictions.v_next,
        &selected_q_current,
        &predictions.q_current_all,
        &predictions.pi_current_all,
        &targets,
    )
    .expect("losses");

    let full = compute_tpn_step(&config, &transitions, &predictions).expect("full step");

    assert_eq!(full.expected_q_current, expected_q_current);
    assert_eq!(full.expected_q_next, expected_q_next);
    assert_eq!(full.selected_q_current, selected_q_current);
    assert_eq!(full.targets, targets);
    assert_eq!(full.losses, losses);
}
