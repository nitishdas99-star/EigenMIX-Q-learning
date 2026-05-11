use ndarray::{Array1, Array2};
use tpn_losses::{PredictionBatch, TpnConfig, TransitionBatch, compute_tpn_step};

#[test]
fn stress_batch_runs_for_large_dimensions() {
    let b = 10_000usize;
    let d = 16usize;
    let a = 8usize;

    let states = Array2::from_shape_fn((b, d), |(i, j)| (i * (j + 1)) as f64 * 1e-4);
    let next_states = Array2::from_shape_fn((b, d), |(i, j)| (i * (j + 2)) as f64 * 1e-4 + 0.01);
    let actions = (0..b).map(|i| i % a).collect::<Vec<_>>();
    let rewards = Array1::from_iter((0..b).map(|i| (i % 23) as f64 - 11.0));
    let dones = (0..b).map(|i| i.is_multiple_of(17)).collect::<Vec<_>>();

    let v_current = Array1::from_iter((0..b).map(|i| (i % 29) as f64 * 0.01));
    let v_next = Array1::from_iter((0..b).map(|i| (i % 31) as f64 * 0.01));

    let q_current_all = Array2::from_shape_fn((b, a), |(i, j)| ((i + j) % 19) as f64 * 0.1);
    let q_next_all = Array2::from_shape_fn((b, a), |(i, j)| ((i * 2 + j) % 21) as f64 * 0.1);

    let denom: f64 = (1..=a).map(|x| x as f64).sum();
    let pi_current_all = Array2::from_shape_fn((b, a), |(_, j)| (j as f64 + 1.0) / denom);
    let pi_next_all = Array2::from_shape_fn((b, a), |(_, j)| (a as f64 - j as f64) / denom);

    let batch = TransitionBatch {
        states,
        actions,
        rewards,
        next_states,
        dones,
    };

    let preds = PredictionBatch {
        v_current,
        v_next,
        q_current_all,
        q_next_all,
        pi_current_all,
        pi_next_all,
    };

    let out = compute_tpn_step(&TpnConfig::default(), &batch, &preds)
        .expect("stress step should succeed");

    assert_eq!(out.expected_q_current.len(), b);
    assert_eq!(out.expected_q_next.len(), b);
    assert_eq!(out.selected_q_current.len(), b);
    assert!(out.losses.loss_total.is_finite());
}
