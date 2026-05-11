use hetup_q::{
    epsilon_greedy_action, normalized_gap_for_state, ActionLayout, OptimalActions, QTable,
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

#[test]
fn cross_module_policy_update_consistency() {
    let layout = ActionLayout {
        actions_per_state: vec![3],
    };
    let q1 = QTable::from_values(layout.clone(), vec![vec![1.0, 0.0, -1.0]]).expect("q1");
    let q2 = QTable::from_values(layout, vec![vec![1.0, 0.5, -2.0]]).expect("q2");
    let mut rng = ChaCha8Rng::seed_from_u64(77);
    let action = epsilon_greedy_action(&q1, &q2, 0, 0.0, &mut rng).expect("action");
    assert_eq!(action, 0);

    let gap = normalized_gap_for_state(
        &q1,
        &q2,
        0,
        &OptimalActions {
            actions: vec![vec![0]],
        },
    )
    .expect("gap");
    assert!(gap > 0.0);
}
