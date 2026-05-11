#[cfg(feature = "bench")]
use criterion::{Criterion, criterion_group, criterion_main};
#[cfg(feature = "bench")]
use nashq::{
    GameSpec, LearningRateSchedule, NashQLearner, PureEquilibriumMode, PureEquilibriumScanner,
    TransitionSample,
};

#[cfg(feature = "bench")]
fn bench_single_step(c: &mut Criterion) {
    c.bench_function("nashq_single_step", |b| {
        let spec = GameSpec::new(2, 4, vec![4, 4], 0.95, 1e-10).expect("spec");
        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
        let schedule = LearningRateSchedule::Constant(0.1);
        let mut learner = NashQLearner::with_zero_q(spec, solver, schedule).expect("learner");

        let sample = TransitionSample {
            state: 0,
            joint_action: vec![0, 0],
            rewards: vec![1.0, 1.0],
            next_state: 1,
        };

        b.iter(|| {
            let _ = learner.update(&sample);
        });
    });
}

#[cfg(feature = "bench")]
criterion_group!(q_update_benches, bench_single_step);
#[cfg(feature = "bench")]
criterion_main!(q_update_benches);

#[cfg(not(feature = "bench"))]
fn main() {}
