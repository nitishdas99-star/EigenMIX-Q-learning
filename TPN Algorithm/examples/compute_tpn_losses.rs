use ndarray::array;
use tpn_losses::{PolicyLossMode, PredictionBatch, TpnConfig, TransitionBatch, compute_tpn_step};

fn main() {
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

    let out = compute_tpn_step(&config, &transitions, &predictions)
        .expect("example compute_tpn_step should succeed");

    println!("loss_total = {:.6}", out.losses.loss_total);
    println!("loss_q     = {:.6}", out.losses.loss_q);
    println!("loss_v     = {:.6}", out.losses.loss_v);
    println!("loss_p     = {:.6}", out.losses.loss_p);
}
