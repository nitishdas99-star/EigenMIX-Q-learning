use hetup_q::{
    hetup_update, normalized_gap_for_state, ActionLayout, HetUpError, LearningParams,
    OptimalActions, QTable, Transition,
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

#[test]
fn edge_case_single_state_single_action_terminal() {
    let layout = ActionLayout {
        actions_per_state: vec![1],
    };
    let mut q1 = QTable::zeros(layout.clone()).expect("q1");
    let mut q2 = QTable::zeros(layout).expect("q2");
    let optimal = OptimalActions {
        actions: vec![vec![0]],
    };
    let mut rng = ChaCha8Rng::seed_from_u64(3);
    let report = hetup_update(
        &mut q1,
        &mut q2,
        Transition {
            state: 0,
            action: 0,
            reward: 1.0,
            next_state: 1234,
            done: true,
        },
        &optimal,
        LearningParams {
            alpha: 1.0,
            gamma: 0.9,
            epsilon: 0.0,
        },
        &mut rng,
    )
    .expect("terminal update");
    assert_eq!(report.new_value, 1.0);

    let gap_err = normalized_gap_for_state(&q1, &q2, 0, &optimal).expect_err("expected error");
    assert!(matches!(gap_err, HetUpError::MissingSuboptimalAction));
}
