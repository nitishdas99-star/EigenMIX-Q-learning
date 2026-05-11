use hetup_q::{
    hetup_update, ActionLayout, LearningParams, OptimalActions, QTable, TargetKind, Transition,
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

#[test]
fn golden_single_overestimate_update() {
    let layout = ActionLayout {
        actions_per_state: vec![2, 2],
    };
    let mut q1 =
        QTable::from_values(layout.clone(), vec![vec![0.2, 0.0], vec![1.0, 0.5]]).expect("q1");
    let mut q2 = QTable::from_values(layout, vec![vec![0.1, 0.0], vec![0.9, 0.8]]).expect("q2");
    let optimal = OptimalActions {
        actions: vec![vec![0], vec![0]],
    };
    let params = LearningParams {
        alpha: 0.1,
        gamma: 0.9,
        epsilon: 0.05,
    };
    let mut rng = ChaCha8Rng::seed_from_u64(1234);
    let report = hetup_update(
        &mut q1,
        &mut q2,
        Transition {
            state: 0,
            action: 0,
            reward: 1.0,
            next_state: 1,
            done: false,
        },
        &optimal,
        params,
        &mut rng,
    )
    .expect("update");
    assert_eq!(report.target_kind, TargetKind::Overestimate);
}

#[test]
fn golden_single_underestimate_update() {
    let layout = ActionLayout {
        actions_per_state: vec![2, 2],
    };
    let mut q1 =
        QTable::from_values(layout.clone(), vec![vec![0.2, 0.0], vec![1.0, 0.5]]).expect("q1");
    let mut q2 = QTable::from_values(layout, vec![vec![0.1, 0.0], vec![0.9, 0.8]]).expect("q2");
    let optimal = OptimalActions {
        actions: vec![vec![0], vec![0]],
    };
    let params = LearningParams {
        alpha: 0.1,
        gamma: 0.9,
        epsilon: 0.05,
    };
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let report = hetup_update(
        &mut q1,
        &mut q2,
        Transition {
            state: 0,
            action: 1,
            reward: 1.0,
            next_state: 1,
            done: false,
        },
        &optimal,
        params,
        &mut rng,
    )
    .expect("update");
    assert_eq!(report.target_kind, TargetKind::Underestimate);
}
