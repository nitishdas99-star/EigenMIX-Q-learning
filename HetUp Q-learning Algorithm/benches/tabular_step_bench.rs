#[cfg(feature = "bench")]
use criterion::{black_box, criterion_group, criterion_main, Criterion};
#[cfg(feature = "bench")]
use hetup_q::{hetup_update, ActionLayout, LearningParams, OptimalActions, QTable, Transition};
#[cfg(feature = "bench")]
use rand::SeedableRng;
#[cfg(feature = "bench")]
use rand_chacha::ChaCha8Rng;

#[cfg(feature = "bench")]
fn bench_tabular_step(c: &mut Criterion) {
    let layout = ActionLayout {
        actions_per_state: vec![8; 64],
    };
    let optimal = OptimalActions {
        actions: (0..64).map(|_| vec![0]).collect(),
    };
    let params = LearningParams {
        alpha: 0.1,
        gamma: 0.99,
        epsilon: 0.1,
    };

    c.bench_function("hetup_tabular_step", |b| {
        b.iter(|| {
            let mut q1 = QTable::zeros(layout.clone()).expect("q1");
            let mut q2 = QTable::zeros(layout.clone()).expect("q2");
            let mut rng = ChaCha8Rng::seed_from_u64(2026);
            let _ = hetup_update(
                &mut q1,
                &mut q2,
                Transition {
                    state: 0,
                    action: 0,
                    reward: black_box(1.0),
                    next_state: 1,
                    done: false,
                },
                &optimal,
                params,
                &mut rng,
            )
            .expect("update");
        })
    });
}

#[cfg(feature = "bench")]
criterion_group!(benches, bench_tabular_step);
#[cfg(feature = "bench")]
criterion_main!(benches);

#[cfg(not(feature = "bench"))]
fn main() {}
