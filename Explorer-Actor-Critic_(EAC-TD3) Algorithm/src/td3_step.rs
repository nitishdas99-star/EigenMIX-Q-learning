use rand::Rng;

use crate::action_selection::{
    ActionBounds, MixedActions, add_noise_and_clip, mix_actor_explorer_actions,
};
use crate::core::{
    ActionBatch, DeterministicPolicy, EacError, ObjectiveValue, QPairBatch, Scalar, Td3NoiseConfig,
    TransitionBatch, TwinCritic, validate_discount, validate_nonnegative, validate_probability,
    validate_tau,
};
use crate::critic_targets::{CriticLosses, TargetBatch, td3_targets, twin_critic_mse_losses};
use crate::eac_objectives::{eac_explorer_objective, eac_td3_actor_objective};
use crate::stochastic::{clipped_gaussian_noise, gaussian_noise};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EacTd3Config {
    pub gamma: Scalar,
    pub beta: Scalar,
    pub tau: Scalar,
    pub explorer_probability: Scalar,
    pub noise: Td3NoiseConfig,
}

impl EacTd3Config {
    pub fn validate(&self) -> Result<(), EacError> {
        validate_discount(self.gamma)?;
        validate_nonnegative("beta", self.beta)?;
        validate_tau(self.tau)?;
        validate_probability("explorer_probability", self.explorer_probability)?;
        self.noise.validate()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EacTd3BatchOutput {
    pub targets: TargetBatch,
    pub critic_losses: CriticLosses,
    pub actor_objective: ObjectiveValue,
    pub explorer_objective: ObjectiveValue,
}

#[allow(clippy::too_many_arguments)]
pub fn select_eac_td3_environment_actions<P, E, R>(
    rng: &mut R,
    states: &[Scalar],
    batch: usize,
    state_dim: usize,
    action_dim: usize,
    actor: &P,
    explorer: &E,
    explorer_probability: Scalar,
    interaction_sigma: Scalar,
    action_bounds: Option<&ActionBounds>,
) -> Result<MixedActions, EacError>
where
    P: DeterministicPolicy,
    E: DeterministicPolicy,
    R: Rng + ?Sized,
{
    let actor_actions = actor.actions(states, batch, state_dim)?;
    validate_action_shape("actor", &actor_actions, batch, action_dim)?;

    let explorer_actions = explorer.actions(states, batch, state_dim)?;
    validate_action_shape("explorer", &explorer_actions, batch, action_dim)?;

    let mixed =
        mix_actor_explorer_actions(rng, &actor_actions, &explorer_actions, explorer_probability)?;

    let noise = gaussian_noise(rng, batch * action_dim, interaction_sigma)?;
    let noisy = add_noise_and_clip(&mixed.actions, &noise, action_bounds)?;

    Ok(MixedActions {
        actions: noisy,
        used_explorer: mixed.used_explorer,
    })
}

#[allow(clippy::too_many_arguments)]
pub fn compute_eac_td3_losses<P, E, C, R>(
    rng: &mut R,
    batch: &TransitionBatch,
    actor: &P,
    explorer: &E,
    current_critic: &C,
    target_actor: &P,
    target_critic: &C,
    config: &EacTd3Config,
    action_bounds: Option<&ActionBounds>,
) -> Result<EacTd3BatchOutput, EacError>
where
    P: DeterministicPolicy,
    E: DeterministicPolicy,
    C: TwinCritic,
    R: rand::Rng + ?Sized,
{
    batch.validate()?;
    config.validate()?;

    let batch_size = batch.shape.batch;
    let state_dim = batch.shape.state_dim;
    let action_dim = batch.shape.action_dim;

    // Environment interaction action path (E8): actor/explorer mixing + interaction noise.
    let _interaction_actions = select_eac_td3_environment_actions(
        rng,
        &batch.states,
        batch_size,
        state_dim,
        action_dim,
        actor,
        explorer,
        config.explorer_probability,
        config.noise.interaction_sigma,
        action_bounds,
    )?;

    let next_actions = target_actor.actions(&batch.next_states, batch_size, state_dim)?;
    validate_action_shape("target_actor", &next_actions, batch_size, action_dim)?;

    let target_noise = clipped_gaussian_noise(
        rng,
        batch_size * action_dim,
        config.noise.target_sigma,
        config.noise.target_clip,
    )?;
    let target_actions = add_noise_and_clip(&next_actions, &target_noise, action_bounds)?;

    let target_qs =
        target_critic.q_values(&batch.next_states, &target_actions, batch_size, state_dim)?;
    validate_q_shape("target_critic", &target_qs, batch_size)?;

    let targets = td3_targets(&batch.rewards, &batch.masks, config.gamma, &target_qs)?;

    let replay_actions = ActionBatch {
        values: batch.actions.clone(),
        batch: batch_size,
        action_dim,
    };
    replay_actions.validate()?;

    let replay_qs =
        current_critic.q_values(&batch.states, &replay_actions, batch_size, state_dim)?;
    validate_q_shape("current_critic_replay", &replay_qs, batch_size)?;

    let critic_losses = twin_critic_mse_losses(&replay_qs, &targets)?;

    let actor_actions = actor.actions(&batch.states, batch_size, state_dim)?;
    validate_action_shape("actor", &actor_actions, batch_size, action_dim)?;
    let actor_qs = current_critic.q_values(&batch.states, &actor_actions, batch_size, state_dim)?;
    validate_q_shape("current_critic_actor", &actor_qs, batch_size)?;
    let actor_objective = eac_td3_actor_objective(&actor_qs, config.beta)?.value;

    let explorer_actions = explorer.actions(&batch.states, batch_size, state_dim)?;
    validate_action_shape("explorer", &explorer_actions, batch_size, action_dim)?;
    let explorer_qs =
        current_critic.q_values(&batch.states, &explorer_actions, batch_size, state_dim)?;
    validate_q_shape("current_critic_explorer", &explorer_qs, batch_size)?;
    let explorer_objective = eac_explorer_objective(&explorer_qs)?.value;

    Ok(EacTd3BatchOutput {
        targets,
        critic_losses,
        actor_objective,
        explorer_objective,
    })
}

fn validate_action_shape(
    name: &'static str,
    actions: &ActionBatch,
    expected_batch: usize,
    expected_action_dim: usize,
) -> Result<(), EacError> {
    actions.validate()?;

    if actions.batch != expected_batch {
        return Err(EacError::LengthMismatch {
            name: match name {
                "actor" => "actor.batch",
                "explorer" => "explorer.batch",
                "target_actor" => "target_actor.batch",
                _ => "actions.batch",
            },
            expected: expected_batch,
            actual: actions.batch,
        });
    }

    if actions.action_dim != expected_action_dim {
        return Err(EacError::LengthMismatch {
            name: match name {
                "actor" => "actor.action_dim",
                "explorer" => "explorer.action_dim",
                "target_actor" => "target_actor.action_dim",
                _ => "actions.action_dim",
            },
            expected: expected_action_dim,
            actual: actions.action_dim,
        });
    }

    Ok(())
}

fn validate_q_shape(
    name: &'static str,
    qs: &QPairBatch,
    expected_batch: usize,
) -> Result<(), EacError> {
    qs.validate(expected_batch)?;
    if qs.q1.len() != expected_batch || qs.q2.len() != expected_batch {
        return Err(EacError::LengthMismatch {
            name,
            expected: expected_batch,
            actual: qs.q1.len().min(qs.q2.len()),
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::stochastic::seeded_rng;
    use approx::assert_abs_diff_eq;

    #[derive(Clone)]
    struct MatrixPolicy {
        actions: ActionBatch,
    }

    impl DeterministicPolicy for MatrixPolicy {
        fn actions(
            &self,
            _states: &[Scalar],
            _batch: usize,
            _state_dim: usize,
        ) -> Result<ActionBatch, EacError> {
            Ok(self.actions.clone())
        }
    }

    struct LinearCritic {
        q1_bias: Scalar,
        q2_bias: Scalar,
        last_actions: RefCell<Option<Vec<Scalar>>>,
    }

    impl LinearCritic {
        fn new(q1_bias: Scalar, q2_bias: Scalar) -> Self {
            Self {
                q1_bias,
                q2_bias,
                last_actions: RefCell::new(None),
            }
        }
    }

    impl TwinCritic for LinearCritic {
        fn q_values(
            &self,
            _states: &[Scalar],
            actions: &ActionBatch,
            batch: usize,
            _state_dim: usize,
        ) -> Result<QPairBatch, EacError> {
            actions.validate()?;
            if actions.batch != batch {
                return Err(EacError::LengthMismatch {
                    name: "critic.batch",
                    expected: batch,
                    actual: actions.batch,
                });
            }

            *self.last_actions.borrow_mut() = Some(actions.values.clone());

            let mut q1 = Vec::with_capacity(batch);
            let mut q2 = Vec::with_capacity(batch);
            for row in 0..batch {
                let start = row * actions.action_dim;
                let end = start + actions.action_dim;
                let sum_a: Scalar = actions.values[start..end].iter().sum();
                q1.push(sum_a + self.q1_bias);
                q2.push(sum_a + self.q2_bias);
            }

            Ok(QPairBatch { q1, q2 })
        }
    }

    fn batch_two_rows(masks: Vec<Scalar>, rewards: Vec<Scalar>) -> TransitionBatch {
        TransitionBatch {
            states: vec![0.1, 0.2],
            actions: vec![1.0, 2.0],
            rewards,
            next_states: vec![0.3, 0.4],
            masks,
            shape: crate::core::BatchShape {
                batch: 2,
                state_dim: 1,
                action_dim: 1,
            },
        }
    }

    fn base_config() -> EacTd3Config {
        EacTd3Config {
            gamma: 0.5,
            beta: 0.2,
            tau: 0.005,
            explorer_probability: 0.3,
            noise: Td3NoiseConfig {
                interaction_sigma: 0.0,
                target_sigma: 0.0,
                target_clip: 0.5,
            },
        }
    }

    #[test]
    fn td3_losses_hand_checkable_with_stub_backend() {
        let batch = batch_two_rows(vec![1.0, 1.0], vec![0.5, -1.0]);
        let actor = MatrixPolicy {
            actions: ActionBatch {
                values: vec![0.5, 1.5],
                batch: 2,
                action_dim: 1,
            },
        };
        let explorer = MatrixPolicy {
            actions: ActionBatch {
                values: vec![2.0, 1.0],
                batch: 2,
                action_dim: 1,
            },
        };
        let target_actor = MatrixPolicy {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
        };

        let current_critic = LinearCritic::new(1.0, 3.0);
        let target_critic = LinearCritic::new(2.0, 4.0);

        let mut rng = seeded_rng(1);
        let out = compute_eac_td3_losses(
            &mut rng,
            &batch,
            &actor,
            &explorer,
            &current_critic,
            &target_actor,
            &target_critic,
            &base_config(),
            None,
        )
        .expect("td3 step should succeed");

        assert_eq!(out.targets.y, vec![1.5, 0.0]);
        assert_abs_diff_eq!(out.critic_losses.loss_q1, 4.625, epsilon = 1e-12);
        assert_abs_diff_eq!(out.critic_losses.loss_q2, 15.625, epsilon = 1e-12);
        assert_abs_diff_eq!(out.actor_objective.score, 1.8, epsilon = 1e-12);
        assert_abs_diff_eq!(out.explorer_objective.score, 4.5, epsilon = 1e-12);
    }

    #[test]
    fn terminal_rows_do_not_bootstrap() {
        let rewards = vec![5.0, -2.0];
        let batch = batch_two_rows(vec![0.0, 0.0], rewards.clone());

        let actor = MatrixPolicy {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
        };
        let explorer = actor.clone();
        let target_actor = actor.clone();

        let current_critic = LinearCritic::new(0.0, 0.0);
        let target_critic = LinearCritic::new(10.0, 20.0);

        let mut rng = seeded_rng(7);
        let out = compute_eac_td3_losses(
            &mut rng,
            &batch,
            &actor,
            &explorer,
            &current_critic,
            &target_actor,
            &target_critic,
            &base_config(),
            None,
        )
        .expect("td3 step should succeed");

        assert_eq!(out.targets.y, rewards);
    }

    #[test]
    fn actor_objective_uses_conservative_min_std() {
        let batch = batch_two_rows(vec![1.0, 1.0], vec![0.0, 0.0]);
        let actor = MatrixPolicy {
            actions: ActionBatch {
                values: vec![1.0, 2.0],
                batch: 2,
                action_dim: 1,
            },
        };
        let explorer = actor.clone();
        let target_actor = actor.clone();

        let current_critic = LinearCritic::new(1.0, 3.0);
        let target_critic = LinearCritic::new(1.0, 1.0);

        let mut cfg = base_config();
        cfg.beta = 0.5;

        let mut rng = seeded_rng(2);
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
        .expect("td3 step should succeed");

        // q1=[2,3], q2=[4,5], qmin=[2,3], std=[1,1], beta=0.5 => [1.5,2.5], mean=2.0
        assert_abs_diff_eq!(out.actor_objective.score, 2.0, epsilon = 1e-12);
    }

    #[test]
    fn explorer_objective_uses_max_q() {
        let batch = batch_two_rows(vec![1.0, 1.0], vec![0.0, 0.0]);
        let actor = MatrixPolicy {
            actions: ActionBatch {
                values: vec![1.0, 2.0],
                batch: 2,
                action_dim: 1,
            },
        };
        let explorer = actor.clone();
        let target_actor = actor.clone();

        let current_critic = LinearCritic::new(1.0, 3.0);
        let target_critic = LinearCritic::new(1.0, 1.0);

        let mut rng = seeded_rng(2);
        let out = compute_eac_td3_losses(
            &mut rng,
            &batch,
            &actor,
            &explorer,
            &current_critic,
            &target_actor,
            &target_critic,
            &base_config(),
            None,
        )
        .expect("td3 step should succeed");

        // qmax=[4,5] mean=4.5
        assert_abs_diff_eq!(out.explorer_objective.score, 4.5, epsilon = 1e-12);
    }

    #[test]
    fn invalid_config_probability_rejected() {
        let batch = batch_two_rows(vec![1.0, 1.0], vec![0.0, 0.0]);
        let actor = MatrixPolicy {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
        };

        let mut cfg = base_config();
        cfg.explorer_probability = 1.1;

        let current_critic = LinearCritic::new(0.0, 0.0);
        let target_critic = LinearCritic::new(0.0, 0.0);

        let mut rng = seeded_rng(0);
        let result = compute_eac_td3_losses(
            &mut rng,
            &batch,
            &actor,
            &actor,
            &current_critic,
            &actor,
            &target_critic,
            &cfg,
            None,
        );

        assert_eq!(
            result,
            Err(EacError::InvalidProbability {
                name: "explorer_probability",
                value: 1.1,
            })
        );
    }

    #[test]
    fn backend_action_shape_mismatch_rejected() {
        let batch = batch_two_rows(vec![1.0, 1.0], vec![0.0, 0.0]);
        let bad_actor = MatrixPolicy {
            actions: ActionBatch {
                values: vec![0.0, 0.0, 0.0, 0.0],
                batch: 2,
                action_dim: 2,
            },
        };
        let ok = MatrixPolicy {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
        };

        let current_critic = LinearCritic::new(0.0, 0.0);
        let target_critic = LinearCritic::new(0.0, 0.0);
        let mut rng = seeded_rng(3);

        let result = compute_eac_td3_losses(
            &mut rng,
            &batch,
            &bad_actor,
            &ok,
            &current_critic,
            &ok,
            &target_critic,
            &base_config(),
            None,
        );

        assert_eq!(
            result,
            Err(EacError::LengthMismatch {
                name: "actor.action_dim",
                expected: 1,
                actual: 2,
            })
        );
    }

    #[test]
    fn target_noise_clipping_respected() {
        let batch = batch_two_rows(vec![1.0, 1.0], vec![0.0, 0.0]);

        let actor = MatrixPolicy {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
        };
        let explorer = actor.clone();
        let target_actor = actor.clone();

        let current_critic = LinearCritic::new(0.0, 0.0);
        let target_critic = LinearCritic::new(0.0, 0.0);

        let mut cfg = base_config();
        cfg.noise.target_sigma = 100.0;
        cfg.noise.target_clip = 0.1;

        let mut rng = seeded_rng(42);
        let _ = compute_eac_td3_losses(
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
        .expect("td3 step should succeed");

        let seen = target_critic
            .last_actions
            .borrow()
            .clone()
            .expect("target critic should see actions");
        assert!(seen.iter().all(|v| v.abs() <= 0.1 + 1e-12));
    }

    #[test]
    fn deterministic_with_fixed_seed() {
        let batch = batch_two_rows(vec![1.0, 1.0], vec![0.5, -1.0]);
        let actor = MatrixPolicy {
            actions: ActionBatch {
                values: vec![0.1, -0.2],
                batch: 2,
                action_dim: 1,
            },
        };
        let explorer = MatrixPolicy {
            actions: ActionBatch {
                values: vec![0.3, 0.4],
                batch: 2,
                action_dim: 1,
            },
        };

        let current_critic_a = LinearCritic::new(1.0, 2.0);
        let target_critic_a = LinearCritic::new(3.0, 4.0);
        let current_critic_b = LinearCritic::new(1.0, 2.0);
        let target_critic_b = LinearCritic::new(3.0, 4.0);

        let mut cfg = base_config();
        cfg.noise.interaction_sigma = 0.5;
        cfg.noise.target_sigma = 0.25;
        cfg.noise.target_clip = 0.2;

        let mut rng_a = seeded_rng(99);
        let mut rng_b = seeded_rng(99);

        let out_a = compute_eac_td3_losses(
            &mut rng_a,
            &batch,
            &actor,
            &explorer,
            &current_critic_a,
            &actor,
            &target_critic_a,
            &cfg,
            None,
        )
        .expect("td3 step should succeed");

        let out_b = compute_eac_td3_losses(
            &mut rng_b,
            &batch,
            &actor,
            &explorer,
            &current_critic_b,
            &actor,
            &target_critic_b,
            &cfg,
            None,
        )
        .expect("td3 step should succeed");

        assert_eq!(out_a, out_b);
    }

    #[test]
    fn numeric_stability_extreme_rewards() {
        let batch = batch_two_rows(vec![1.0, 1.0], vec![Scalar::MAX, 0.0]);
        let actor = MatrixPolicy {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
        };

        let current_critic = LinearCritic::new(0.0, 0.0);
        let target_critic = LinearCritic::new(10.0, 12.0);

        let mut cfg = base_config();
        cfg.gamma = 1.0;

        let mut rng = seeded_rng(8);
        let result = compute_eac_td3_losses(
            &mut rng,
            &batch,
            &actor,
            &actor,
            &current_critic,
            &actor,
            &target_critic,
            &cfg,
            None,
        );

        assert_eq!(
            result,
            Err(EacError::NonFiniteValue {
                name: "squared_residual",
                index: 0,
            })
        );
    }

    #[test]
    fn tolerance_correctness_decimal_gamma() {
        let batch = batch_two_rows(vec![1.0, 0.5], vec![1.2, -0.4]);
        let actor = MatrixPolicy {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
        };
        let current_critic = LinearCritic::new(0.0, 0.0);
        let target_critic = LinearCritic::new(2.0, 4.0); // min is 2.0

        let mut cfg = base_config();
        cfg.gamma = 0.33;

        let mut rng = seeded_rng(55);
        let out = compute_eac_td3_losses(
            &mut rng,
            &batch,
            &actor,
            &actor,
            &current_critic,
            &actor,
            &target_critic,
            &cfg,
            None,
        )
        .expect("td3 step should succeed");

        assert_abs_diff_eq!(out.targets.y[0], 1.86, epsilon = 1e-12);
        assert_abs_diff_eq!(out.targets.y[1], -0.07, epsilon = 1e-12);
    }
}

#[cfg(all(test, feature = "proptest"))]
mod property_tests {
    use std::cell::RefCell;

    use super::*;
    use crate::stochastic::seeded_rng;
    use proptest::prelude::*;

    #[derive(Clone)]
    struct FixedPolicy {
        values: Vec<Scalar>,
        batch: usize,
        action_dim: usize,
    }

    impl DeterministicPolicy for FixedPolicy {
        fn actions(
            &self,
            _states: &[Scalar],
            _batch: usize,
            _state_dim: usize,
        ) -> Result<ActionBatch, EacError> {
            Ok(ActionBatch {
                values: self.values.clone(),
                batch: self.batch,
                action_dim: self.action_dim,
            })
        }
    }

    struct EqualCritic {
        bias: Scalar,
        last_actions: RefCell<Option<Vec<Scalar>>>,
    }

    impl TwinCritic for EqualCritic {
        fn q_values(
            &self,
            _states: &[Scalar],
            actions: &ActionBatch,
            batch: usize,
            _state_dim: usize,
        ) -> Result<QPairBatch, EacError> {
            actions.validate()?;
            if actions.batch != batch {
                return Err(EacError::LengthMismatch {
                    name: "critic.batch",
                    expected: batch,
                    actual: actions.batch,
                });
            }

            *self.last_actions.borrow_mut() = Some(actions.values.clone());
            let mut q = Vec::with_capacity(batch);
            for row in 0..batch {
                let start = row * actions.action_dim;
                let end = start + actions.action_dim;
                let sum: Scalar = actions.values[start..end].iter().sum();
                q.push(sum + self.bias);
            }
            Ok(QPairBatch {
                q1: q.clone(),
                q2: q,
            })
        }
    }

    fn mk_batch(rewards: Vec<Scalar>, masks: Vec<Scalar>) -> TransitionBatch {
        let n = rewards.len();
        TransitionBatch {
            states: (0..n).map(|i| i as Scalar).collect(),
            actions: vec![0.0; n],
            rewards,
            next_states: (0..n).map(|i| (i as Scalar) + 0.1).collect(),
            masks,
            shape: crate::core::BatchShape {
                batch: n,
                state_dim: 1,
                action_dim: 1,
            },
        }
    }

    fn cfg(gamma: Scalar, p: Scalar) -> EacTd3Config {
        EacTd3Config {
            gamma,
            beta: 0.2,
            tau: 0.01,
            explorer_probability: p,
            noise: Td3NoiseConfig {
                interaction_sigma: 0.0,
                target_sigma: 0.0,
                target_clip: 0.2,
            },
        }
    }

    proptest! {
        #[test]
        fn if_all_masks_zero_targets_equal_rewards(
            rewards in proptest::collection::vec(-1e4f64..1e4f64, 1..32),
            gamma in 0.0f64..=1.0f64,
        ) {
            let n = rewards.len();
            let masks = vec![0.0; n];
            let batch = mk_batch(rewards.clone(), masks);
            let policy = FixedPolicy { values: vec![0.0; n], batch: n, action_dim: 1 };
            let critic = EqualCritic { bias: 1.0, last_actions: RefCell::new(None) };
            let mut rng = seeded_rng(1);

            let out = compute_eac_td3_losses(
                &mut rng,
                &batch,
                &policy,
                &policy,
                &critic,
                &policy,
                &critic,
                &cfg(gamma, 0.3),
                None,
            ).expect("td3 step should succeed");

            prop_assert_eq!(out.targets.y, rewards);
        }

        #[test]
        fn if_gamma_zero_targets_equal_rewards(
            rows in proptest::collection::vec((-1e4f64..1e4f64, 0.0f64..=1.0f64), 1..32),
        ) {
            let rewards: Vec<Scalar> = rows.iter().map(|(r, _)| *r).collect();
            let masks: Vec<Scalar> = rows.iter().map(|(_, m)| *m).collect();
            let n = rewards.len();
            let batch = mk_batch(rewards.clone(), masks);
            let policy = FixedPolicy { values: vec![0.0; n], batch: n, action_dim: 1 };
            let critic = EqualCritic { bias: 3.0, last_actions: RefCell::new(None) };
            let mut rng = seeded_rng(2);

            let out = compute_eac_td3_losses(
                &mut rng,
                &batch,
                &policy,
                &policy,
                &critic,
                &policy,
                &critic,
                &cfg(0.0, 0.4),
                None,
            ).expect("td3 step should succeed");

            prop_assert_eq!(out.targets.y, rewards);
        }

        #[test]
        fn critic_mse_losses_nonnegative(
            rows in proptest::collection::vec((-100.0f64..100.0f64, 0.0f64..=1.0f64), 1..32),
        ) {
            let rewards: Vec<Scalar> = rows.iter().map(|(r, _)| *r).collect();
            let masks: Vec<Scalar> = rows.iter().map(|(_, m)| *m).collect();
            let n = rewards.len();
            let batch = mk_batch(rewards, masks);
            let policy = FixedPolicy { values: vec![0.2; n], batch: n, action_dim: 1 };
            let current = EqualCritic { bias: 0.5, last_actions: RefCell::new(None) };
            let target = EqualCritic { bias: 1.0, last_actions: RefCell::new(None) };
            let mut rng = seeded_rng(3);

            let out = compute_eac_td3_losses(
                &mut rng,
                &batch,
                &policy,
                &policy,
                &current,
                &policy,
                &target,
                &cfg(0.9, 0.5),
                None,
            ).expect("td3 step should succeed");

            prop_assert!(out.critic_losses.loss_q1 >= 0.0);
            prop_assert!(out.critic_losses.loss_q2 >= 0.0);
        }

        #[test]
        fn equal_twin_q_implies_zero_actor_uncertainty_penalty(
            rewards in proptest::collection::vec(-10.0f64..10.0f64, 1..16),
        ) {
            let n = rewards.len();
            let batch = mk_batch(rewards, vec![1.0; n]);
            let actor_policy = FixedPolicy { values: vec![0.3; n], batch: n, action_dim: 1 };
            let critic = EqualCritic { bias: 2.0, last_actions: RefCell::new(None) };
            let mut rng = seeded_rng(4);

            let out = compute_eac_td3_losses(
                &mut rng,
                &batch,
                &actor_policy,
                &actor_policy,
                &critic,
                &actor_policy,
                &critic,
                &cfg(0.9, 0.2),
                None,
            ).expect("td3 step should succeed");

            let q_values = critic
                .last_actions
                .borrow()
                .clone()
                .expect("critic should receive actions");
            let expected_mean = q_values.iter().map(|a| a + 2.0).sum::<Scalar>() / n as Scalar;
            prop_assert!((out.actor_objective.score - expected_mean).abs() <= 1e-10);
        }

        #[test]
        fn p_zero_and_one_select_expected_policy(
            n in 1usize..32,
            seed in any::<u64>(),
        ) {
            let states: Vec<Scalar> = (0..n).map(|i| i as Scalar).collect();
            let actor = FixedPolicy { values: vec![1.0; n], batch: n, action_dim: 1 };
            let explorer = FixedPolicy { values: vec![2.0; n], batch: n, action_dim: 1 };
            let mut rng_a = seeded_rng(seed);
            let mut rng_b = seeded_rng(seed);

            let a = select_eac_td3_environment_actions(
                &mut rng_a,
                &states,
                n,
                1,
                1,
                &actor,
                &explorer,
                0.0,
                0.0,
                None,
            ).expect("selection should succeed");

            let b = select_eac_td3_environment_actions(
                &mut rng_b,
                &states,
                n,
                1,
                1,
                &actor,
                &explorer,
                1.0,
                0.0,
                None,
            ).expect("selection should succeed");

            prop_assert_eq!(a.actions.values, vec![1.0; n]);
            prop_assert!(a.used_explorer.iter().all(|&u| !u));
            prop_assert_eq!(b.actions.values, vec![2.0; n]);
            prop_assert!(b.used_explorer.iter().all(|&u| u));
        }
    }
}
