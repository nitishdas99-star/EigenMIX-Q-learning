use eigenmix_qlearn::{ActionMask, greedy_policy};
use nalgebra::DMatrix;

#[test]
fn small_two_state_golden() {
    let q = DMatrix::from_row_slice(2, 2, &[0.0, 1.0, 2.0, 0.0]);
    let mask =
        ActionMask::new(vec![vec![true, true], vec![true, true]]).expect("valid action mask");

    let policy = greedy_policy(&q, &mask).expect("policy should compute");
    assert_eq!(policy, vec![1, 0]);
}
