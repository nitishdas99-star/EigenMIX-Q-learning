use criterion::{Criterion, criterion_group, criterion_main};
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

fn bench_trainer(c: &mut Criterion) {
    let q0 = DMatrix::zeros(8, 4);
    let observations = DMatrix::from_fn(8, 32, |r, c| ((r + c) as f64) * 0.01);
    let mask =
        ActionMask::new((0..8).map(|_| vec![true, true, true, true]).collect()).expect("mask");
    let config = EigenMixConfig {
        max_iterations: 20,
        components: 2,
        ..EigenMixConfig::default()
    };

    c.bench_function("train_eigenmix_qlearning", |b| {
        b.iter(|| {
            let _ = train_eigenmix_qlearning(
                &q0,
                &observations,
                &mask,
                &ZeroReward,
                &IdentityTransition,
                &config,
            );
        })
    });
}

criterion_group!(benches, bench_trainer);
criterion_main!(benches);
