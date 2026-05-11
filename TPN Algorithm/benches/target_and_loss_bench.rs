use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use ndarray::{Array1, Array2};
use tpn_losses::{PredictionBatch, TpnConfig, TransitionBatch, compute_tpn_step};

fn make_data(b: usize, d: usize, a: usize) -> (TransitionBatch, PredictionBatch) {
    let states = Array2::from_shape_fn((b, d), |(i, j)| (i + j) as f64 * 1e-3);
    let next_states = Array2::from_shape_fn((b, d), |(i, j)| (i + j + 1) as f64 * 1e-3);
    let actions = (0..b).map(|i| i % a).collect::<Vec<_>>();
    let rewards = Array1::from_iter((0..b).map(|i| (i % 7) as f64));
    let dones = (0..b).map(|i| i.is_multiple_of(19)).collect::<Vec<_>>();

    let v_current = Array1::from_iter((0..b).map(|i| (i % 11) as f64 * 0.01));
    let v_next = Array1::from_iter((0..b).map(|i| (i % 13) as f64 * 0.01));

    let q_current_all = Array2::from_shape_fn((b, a), |(i, j)| ((i + j) % 17) as f64 * 0.1);
    let q_next_all = Array2::from_shape_fn((b, a), |(i, j)| ((i * 2 + j) % 23) as f64 * 0.1);

    let pi_current_all = Array2::from_shape_fn((b, a), |(_, _)| 1.0 / a as f64);
    let pi_next_all = Array2::from_shape_fn((b, a), |(_, _)| 1.0 / a as f64);

    (
        TransitionBatch {
            states,
            actions,
            rewards,
            next_states,
            dones,
        },
        PredictionBatch {
            v_current,
            v_next,
            q_current_all,
            q_next_all,
            pi_current_all,
            pi_next_all,
        },
    )
}

fn bench_target_and_loss(c: &mut Criterion) {
    let config = TpnConfig::default();
    let mut group = c.benchmark_group("tpn_step");

    for &b in &[512usize, 4096usize] {
        let (transitions, predictions) = make_data(b, 16, 8);
        group.bench_with_input(BenchmarkId::from_parameter(b), &b, |bencher, _| {
            bencher.iter(|| {
                let output = compute_tpn_step(&config, &transitions, &predictions)
                    .expect("benchmark compute_tpn_step should not fail");
                std::hint::black_box(output);
            });
        });
    }

    group.finish();
}

criterion_group!(benches, bench_target_and_loss);
criterion_main!(benches);
