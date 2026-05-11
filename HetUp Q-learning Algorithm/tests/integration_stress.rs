use hetup_q::{hetup_update, ActionLayout, LearningParams, OptimalActions, QTable, Transition};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

#[test]
fn stress_many_states_many_actions() {
    let n_states = 20usize;
    let n_actions = 8usize;
    let layout = ActionLayout {
        actions_per_state: vec![n_actions; n_states],
    };
    let mut q1 = QTable::zeros(layout.clone()).expect("q1");
    let mut q2 = QTable::zeros(layout.clone()).expect("q2");
    let optimal = OptimalActions {
        actions: (0..n_states).map(|_| vec![0]).collect(),
    };
    let params = LearningParams {
        alpha: 0.1,
        gamma: 0.99,
        epsilon: 0.1,
    };
    let mut rng = ChaCha8Rng::seed_from_u64(9001);
    for step in 0..1_000usize {
        let state = step % n_states;
        let action = step % n_actions;
        let next_state = (state + 1) % n_states;
        let _ = hetup_update(
            &mut q1,
            &mut q2,
            Transition {
                state,
                action,
                reward: 1.0,
                next_state,
                done: false,
            },
            &optimal,
            params,
            &mut rng,
        )
        .expect("stress update");
    }
}
