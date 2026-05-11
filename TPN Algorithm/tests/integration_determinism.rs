use ndarray::array;
use tpn_losses::{ReplayBuffer, Transition};

fn transition(id: usize) -> Transition {
    Transition {
        state: array![id as f64, id as f64 + 0.5],
        action: id % 3,
        reward: id as f64 * 0.25,
        next_state: array![id as f64 + 1.0, id as f64 + 1.5],
        done: id.is_multiple_of(4),
    }
}

#[test]
fn replay_buffer_sampling_is_deterministic_for_seed_12345() {
    let mut rb = ReplayBuffer::new(16, 2).expect("capacity should be valid");
    for id in 0..10 {
        rb.push(transition(id)).expect("push should succeed");
    }

    let sample_a = rb
        .sample_with_seed(12, 12345)
        .expect("sample should succeed");
    let sample_b = rb
        .sample_with_seed(12, 12345)
        .expect("sample should succeed");

    assert_eq!(sample_a.actions, sample_b.actions);
    assert_eq!(sample_a.rewards, sample_b.rewards);
    assert_eq!(sample_a.dones, sample_b.dones);
    assert_eq!(sample_a.states, sample_b.states);
    assert_eq!(sample_a.next_states, sample_b.next_states);
}
