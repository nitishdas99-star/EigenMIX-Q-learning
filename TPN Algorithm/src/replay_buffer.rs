use ndarray::{Array1, Array2};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::core::{Float, TpnError, Transition, TransitionBatch};

#[derive(Debug, Clone)]
pub struct ReplayBuffer {
    capacity: usize,
    state_dim: usize,
    data: Vec<Transition>,
    next_insert: usize,
}

impl ReplayBuffer {
    pub fn new(capacity: usize, state_dim: usize) -> Result<Self, TpnError> {
        if capacity == 0 {
            return Err(TpnError::InvalidCapacity { capacity });
        }
        if state_dim == 0 {
            return Err(TpnError::DimensionMismatch {
                field: "state_dim",
                expected: vec![1],
                found: vec![0],
            });
        }

        Ok(Self {
            capacity,
            state_dim,
            data: Vec::with_capacity(capacity),
            next_insert: 0,
        })
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn state_dim(&self) -> usize {
        self.state_dim
    }

    pub fn push(&mut self, transition: Transition) -> Result<(), TpnError> {
        self.validate_transition(&transition)?;

        if self.data.len() < self.capacity {
            self.data.push(transition);
        } else {
            self.data[self.next_insert] = transition;
        }

        self.next_insert = (self.next_insert + 1) % self.capacity;
        Ok(())
    }

    pub fn sample_with_seed(
        &self,
        batch_size: usize,
        seed: u64,
    ) -> Result<TransitionBatch, TpnError> {
        let mut rng = StdRng::seed_from_u64(seed);
        self.sample_with_rng(batch_size, &mut rng)
    }

    pub fn sample_with_rng<R: Rng + ?Sized>(
        &self,
        batch_size: usize,
        rng: &mut R,
    ) -> Result<TransitionBatch, TpnError> {
        if batch_size == 0 {
            return Err(TpnError::InvalidSampleSize {
                requested: batch_size,
            });
        }
        if self.data.is_empty() {
            return Err(TpnError::ReplayBufferEmpty);
        }

        let indices: Vec<usize> = (0..batch_size)
            .map(|_| rng.gen_range(0..self.data.len()))
            .collect();

        Ok(self.build_batch_from_indices(&indices))
    }

    fn validate_transition(&self, transition: &Transition) -> Result<(), TpnError> {
        if transition.state.len() != self.state_dim {
            return Err(TpnError::DimensionMismatch {
                field: "transition.state",
                expected: vec![self.state_dim],
                found: vec![transition.state.len()],
            });
        }
        if transition.next_state.len() != self.state_dim {
            return Err(TpnError::DimensionMismatch {
                field: "transition.next_state",
                expected: vec![self.state_dim],
                found: vec![transition.next_state.len()],
            });
        }

        for (index, value) in transition.state.iter().copied().enumerate() {
            if !value.is_finite() {
                return Err(TpnError::NonFiniteValue {
                    field: "transition.state",
                    index,
                });
            }
        }
        for (index, value) in transition.next_state.iter().copied().enumerate() {
            if !value.is_finite() {
                return Err(TpnError::NonFiniteValue {
                    field: "transition.next_state",
                    index,
                });
            }
        }
        if !transition.reward.is_finite() {
            return Err(TpnError::NonFiniteValue {
                field: "transition.reward",
                index: 0,
            });
        }

        Ok(())
    }

    fn build_batch_from_indices(&self, indices: &[usize]) -> TransitionBatch {
        let b = indices.len();

        let states =
            Array2::from_shape_fn((b, self.state_dim), |(i, j)| self.data[indices[i]].state[j]);
        let next_states = Array2::from_shape_fn((b, self.state_dim), |(i, j)| {
            self.data[indices[i]].next_state[j]
        });
        let rewards = Array1::from_iter(indices.iter().map(|&i| self.data[i].reward as Float));
        let actions = indices.iter().map(|&i| self.data[i].action).collect();
        let dones = indices.iter().map(|&i| self.data[i].done).collect();

        TransitionBatch {
            states,
            actions,
            rewards,
            next_states,
            dones,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ndarray::array;
    use proptest::prelude::*;

    fn transition(id: usize, reward: Float) -> Transition {
        Transition {
            state: array![id as Float, id as Float + 1.0],
            action: id % 3,
            reward,
            next_state: array![id as Float + 2.0, id as Float + 3.0],
            done: id.is_multiple_of(2),
        }
    }

    #[test]
    fn push_and_sample_hand_checkable_single_transition() {
        let mut rb = ReplayBuffer::new(4, 2).expect("buffer should initialize");
        rb.push(transition(7, 2.5)).expect("push should succeed");

        let batch = rb.sample_with_seed(3, 42).expect("sampling should succeed");

        assert_eq!(batch.states, array![[7.0, 8.0], [7.0, 8.0], [7.0, 8.0]]);
        assert_eq!(batch.actions, vec![1, 1, 1]);
        assert_eq!(batch.rewards, array![2.5, 2.5, 2.5]);
        assert_eq!(
            batch.next_states,
            array![[9.0, 10.0], [9.0, 10.0], [9.0, 10.0]]
        );
        assert_eq!(batch.dones, vec![false, false, false]);
    }

    #[test]
    fn minimum_capacity_one_evicts_oldest() {
        let mut rb = ReplayBuffer::new(1, 2).expect("buffer should initialize");
        rb.push(transition(0, 1.0))
            .expect("first push should succeed");
        rb.push(transition(1, 2.0))
            .expect("second push should evict oldest");

        let batch = rb.sample_with_seed(5, 1).expect("sampling should succeed");
        assert_eq!(
            batch.states,
            array![[1.0, 2.0], [1.0, 2.0], [1.0, 2.0], [1.0, 2.0], [1.0, 2.0]]
        );
        assert_eq!(batch.rewards, array![2.0, 2.0, 2.0, 2.0, 2.0]);
    }

    #[test]
    fn capacity_boundary_len_never_exceeds_capacity() {
        let mut rb = ReplayBuffer::new(3, 2).expect("buffer should initialize");
        for i in 0..20 {
            rb.push(transition(i, i as Float))
                .expect("push should succeed");
            assert!(rb.len() <= rb.capacity());
        }
        assert_eq!(rb.len(), 3);
    }

    #[test]
    fn sample_empty_buffer_errors() {
        let rb = ReplayBuffer::new(4, 2).expect("buffer should initialize");
        let err = rb
            .sample_with_seed(1, 123)
            .expect_err("sampling empty buffer should fail");
        assert!(matches!(err, TpnError::ReplayBufferEmpty));
    }

    #[test]
    fn push_dimension_mismatch_errors() {
        let mut rb = ReplayBuffer::new(4, 2).expect("buffer should initialize");
        let bad = Transition {
            state: array![1.0, 2.0, 3.0],
            action: 0,
            reward: 0.0,
            next_state: array![1.5, 2.5, 3.5],
            done: false,
        };

        let err = rb.push(bad).expect_err("dimension mismatch should fail");
        assert!(matches!(err, TpnError::DimensionMismatch { .. }));
    }

    #[test]
    fn sample_with_same_seed_is_deterministic() {
        let mut rb = ReplayBuffer::new(8, 2).expect("buffer should initialize");
        for i in 0..6 {
            rb.push(transition(i, i as Float))
                .expect("push should succeed");
        }

        let a = rb
            .sample_with_seed(10, 12345)
            .expect("sample A should succeed");
        let b = rb
            .sample_with_seed(10, 12345)
            .expect("sample B should succeed");

        assert_eq!(a.states, b.states);
        assert_eq!(a.actions, b.actions);
        assert_eq!(a.rewards, b.rewards);
        assert_eq!(a.next_states, b.next_states);
        assert_eq!(a.dones, b.dones);
    }

    #[test]
    fn numeric_stability_extreme_rewards_remain_finite() {
        let mut rb = ReplayBuffer::new(3, 2).expect("buffer should initialize");
        rb.push(transition(0, Float::MAX / 4.0))
            .expect("large finite reward should be accepted");
        rb.push(transition(1, -Float::MAX / 4.0))
            .expect("large finite negative reward should be accepted");

        let batch = rb
            .sample_with_seed(100, 7)
            .expect("sampling should succeed");
        assert!(batch.rewards.iter().all(|x| x.is_finite()));
    }

    #[test]
    fn zero_sample_size_errors() {
        let mut rb = ReplayBuffer::new(2, 2).expect("buffer should initialize");
        rb.push(transition(0, 1.0)).expect("push should succeed");

        let err = rb
            .sample_with_seed(0, 0)
            .expect_err("zero sample size should fail");
        assert!(matches!(err, TpnError::InvalidSampleSize { .. }));
    }

    proptest! {
        #[test]
        fn prop_len_never_exceeds_capacity(capacity in 1usize..32, n_push in 0usize..256) {
            let mut rb = ReplayBuffer::new(capacity, 2).expect("buffer should initialize");
            for i in 0..n_push {
                rb.push(transition(i, i as Float)).expect("push should succeed");
                prop_assert!(rb.len() <= capacity);
            }
        }

        #[test]
        fn prop_sampled_batch_has_requested_rows(
            capacity in 1usize..16,
            n_push in 1usize..64,
            batch_size in 1usize..64,
            seed in any::<u64>(),
        ) {
            let mut rb = ReplayBuffer::new(capacity, 2).expect("buffer should initialize");
            for i in 0..n_push {
                rb.push(transition(i, i as Float)).expect("push should succeed");
            }

            let batch = rb.sample_with_seed(batch_size, seed).expect("sampling should succeed");
            prop_assert_eq!(batch.states.nrows(), batch_size);
            prop_assert_eq!(batch.next_states.nrows(), batch_size);
            prop_assert_eq!(batch.actions.len(), batch_size);
            prop_assert_eq!(batch.rewards.len(), batch_size);
            prop_assert_eq!(batch.dones.len(), batch_size);
        }

        #[test]
        fn prop_same_seed_same_buffer_same_sample(
            capacity in 1usize..16,
            n_push in 1usize..64,
            batch_size in 1usize..64,
            seed in any::<u64>(),
        ) {
            let mut rb = ReplayBuffer::new(capacity, 2).expect("buffer should initialize");
            for i in 0..n_push {
                rb.push(transition(i, i as Float)).expect("push should succeed");
            }

            let a = rb.sample_with_seed(batch_size, seed).expect("sample A should succeed");
            let b = rb.sample_with_seed(batch_size, seed).expect("sample B should succeed");

            prop_assert_eq!(a.states, b.states);
            prop_assert_eq!(a.next_states, b.next_states);
            prop_assert_eq!(a.actions, b.actions);
            prop_assert_eq!(a.rewards, b.rewards);
            prop_assert_eq!(a.dones, b.dones);
        }
    }
}
