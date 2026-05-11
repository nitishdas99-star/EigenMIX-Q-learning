use hetup_q::{hetup_update, ActionLayout, LearningParams, OptimalActions, QTable, Transition};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

#[test]
fn determinism_fixed_seed_replay() {
    let layout = ActionLayout {
        actions_per_state: vec![2, 2],
    };
    let params = LearningParams {
        alpha: 0.2,
        gamma: 0.9,
        epsilon: 0.1,
    };
    let optimal = OptimalActions {
        actions: vec![vec![0], vec![1]],
    };

    let mut q1_a = QTable::zeros(layout.clone()).expect("q1_a");
    let mut q2_a = QTable::zeros(layout.clone()).expect("q2_a");
    let mut q1_b = QTable::zeros(layout.clone()).expect("q1_b");
    let mut q2_b = QTable::zeros(layout).expect("q2_b");
    let mut rng_a = ChaCha8Rng::seed_from_u64(2026);
    let mut rng_b = ChaCha8Rng::seed_from_u64(2026);

    for step in 0..100usize {
        let tr = Transition {
            state: step % 2,
            action: step % 2,
            reward: 1.0,
            next_state: (step + 1) % 2,
            done: false,
        };
        let _ =
            hetup_update(&mut q1_a, &mut q2_a, tr, &optimal, params, &mut rng_a).expect("update a");
        let _ =
            hetup_update(&mut q1_b, &mut q2_b, tr, &optimal, params, &mut rng_b).expect("update b");
    }

    assert_eq!(q1_a, q1_b);
    assert_eq!(q2_a, q2_b);
}
