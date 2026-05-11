use eac_math::{
    ActionBatch, BatchShape, DeterministicPolicy, EacTd3Config, QPairBatch, Td3NoiseConfig,
    TransitionBatch, TwinCritic, compute_eac_td3_losses,
};

#[derive(Clone)]
struct FixedPolicy {
    actions: ActionBatch,
}

impl DeterministicPolicy for FixedPolicy {
    fn actions(
        &self,
        _states: &[f64],
        _batch: usize,
        _state_dim: usize,
    ) -> Result<ActionBatch, eac_math::EacError> {
        Ok(self.actions.clone())
    }
}

struct LinearCritic {
    q1_bias: f64,
    q2_bias: f64,
}

impl TwinCritic for LinearCritic {
    fn q_values(
        &self,
        _states: &[f64],
        actions: &ActionBatch,
        batch: usize,
        _state_dim: usize,
    ) -> Result<QPairBatch, eac_math::EacError> {
        let mut q1 = Vec::with_capacity(batch);
        let mut q2 = Vec::with_capacity(batch);
        for row in 0..batch {
            let idx = row * actions.action_dim;
            let a = actions.values[idx];
            q1.push(a + self.q1_bias);
            q2.push(a + self.q2_bias);
        }
        Ok(QPairBatch { q1, q2 })
    }
}

#[test]
fn integration_td3_fixed_batch_golden_target() {
    let batch = TransitionBatch {
        states: vec![0.1, 0.2],
        actions: vec![1.0, 2.0],
        rewards: vec![0.5, -1.0],
        next_states: vec![0.3, 0.4],
        masks: vec![1.0, 1.0],
        shape: BatchShape {
            batch: 2,
            state_dim: 1,
            action_dim: 1,
        },
    };

    let actor = FixedPolicy {
        actions: ActionBatch {
            values: vec![0.5, 1.5],
            batch: 2,
            action_dim: 1,
        },
    };
    let explorer = FixedPolicy {
        actions: ActionBatch {
            values: vec![2.0, 1.0],
            batch: 2,
            action_dim: 1,
        },
    };
    let target_actor = FixedPolicy {
        actions: ActionBatch {
            values: vec![0.0, 0.0],
            batch: 2,
            action_dim: 1,
        },
    };

    let current_critic = LinearCritic {
        q1_bias: 1.0,
        q2_bias: 3.0,
    };
    let target_critic = LinearCritic {
        q1_bias: 2.0,
        q2_bias: 4.0,
    };

    let cfg = EacTd3Config {
        gamma: 0.5,
        beta: 0.2,
        tau: 0.005,
        explorer_probability: 0.3,
        noise: Td3NoiseConfig {
            interaction_sigma: 0.0,
            target_sigma: 0.0,
            target_clip: 0.5,
        },
    };

    let mut rng = eac_math::seeded_rng(1);
    let out = compute_eac_td3_losses(
        &mut rng,
        &batch,
        &actor,
        &explorer,
        &current_critic,
        &target_actor,
        &target_critic,
        &cfg,
        None,
    )
    .expect("td3 integration should succeed");

    assert_eq!(out.targets.y, vec![1.5, 0.0]);
}
