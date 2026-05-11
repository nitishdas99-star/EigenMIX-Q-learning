use rand::Rng;

use crate::action_selection::{MixedActions, mix_actor_explorer_actions};
use crate::core::{
    ActionBatch, DeterministicPolicy, EacError, ObjectiveValue, QPairBatch, Scalar,
    StochasticPolicy, TransitionBatch, TwinCritic, validate_discount, validate_finite_slice,
    validate_nonnegative, validate_probability, validate_tau,
};
use crate::critic_targets::{CriticLosses, TargetBatch, sac_targets, twin_critic_mse_losses};
use crate::eac_objectives::{eac_explorer_objective, eac_sac_actor_objective};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EacSacConfig {
    pub gamma: Scalar,
    pub alpha: Scalar,
    pub beta: Scalar,
    pub tau: Scalar,
    pub explorer_probability: Scalar,
}

impl EacSacConfig {
    pub fn validate(&self) -> Result<(), EacError> {
        validate_discount(self.gamma)?;
        validate_nonnegative("alpha", self.alpha)?;
        validate_nonnegative("beta", self.beta)?;
        validate_tau(self.tau)?;
        validate_probability("explorer_probability", self.explorer_probability)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct EacSacBatchOutput {
    pub targets: TargetBatch,
    pub critic_losses: CriticLosses,
    pub actor_objective: ObjectiveValue,
    pub explorer_objective: ObjectiveValue,
}

#[allow(clippy::too_many_arguments)]
pub fn select_eac_sac_environment_actions<A, E, R>(
    rng: &mut R,
    states: &[Scalar],
    batch: usize,
    state_dim: usize,
    action_dim: usize,
    actor: &A,
    explorer: &E,
    explorer_probability: Scalar,
) -> Result<MixedActions, EacError>
where
    A: StochasticPolicy,
    E: DeterministicPolicy,
    R: Rng + ?Sized,
{
    validate_probability("explorer_probability", explorer_probability)?;

    let (actor_actions, actor_logp) = actor.sample_actions_and_logp(states, batch, state_dim)?;
    validate_action_shape("actor", &actor_actions, batch, action_dim)?;
    validate_logp("actor_logp", &actor_logp, batch)?;

    let explorer_actions = explorer.actions(states, batch, state_dim)?;
    validate_action_shape("explorer", &explorer_actions, batch, action_dim)?;

    mix_actor_explorer_actions(rng, &actor_actions, &explorer_actions, explorer_probability)
}

pub fn compute_eac_sac_losses<A, E, C>(
    batch: &TransitionBatch,
    actor: &A,
    explorer: &E,
    current_critic: &C,
    target_critic: &C,
    config: &EacSacConfig,
) -> Result<EacSacBatchOutput, EacError>
where
    A: StochasticPolicy,
    E: DeterministicPolicy,
    C: TwinCritic,
{
    batch.validate()?;
    config.validate()?;

    let batch_size = batch.shape.batch;
    let state_dim = batch.shape.state_dim;
    let action_dim = batch.shape.action_dim;

    let (next_actions, next_logp) =
        actor.sample_actions_and_logp(&batch.next_states, batch_size, state_dim)?;
    validate_action_shape("actor", &next_actions, batch_size, action_dim)?;
    validate_logp("next_logp", &next_logp, batch_size)?;

    let target_qs =
        target_critic.q_values(&batch.next_states, &next_actions, batch_size, state_dim)?;
    validate_q_shape("target_critic", &target_qs, batch_size)?;

    let targets = sac_targets(
        &batch.rewards,
        &batch.masks,
        config.gamma,
        config.alpha,
        &target_qs,
        &next_logp,
    )?;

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

    let (actor_actions, actor_logp) =
        actor.sample_actions_and_logp(&batch.states, batch_size, state_dim)?;
    validate_action_shape("actor", &actor_actions, batch_size, action_dim)?;
    validate_logp("actor_logp", &actor_logp, batch_size)?;

    let actor_qs = current_critic.q_values(&batch.states, &actor_actions, batch_size, state_dim)?;
    validate_q_shape("current_critic_actor", &actor_qs, batch_size)?;

    let actor_objective =
        eac_sac_actor_objective(&actor_qs, &actor_logp, config.alpha, config.beta, None)?.value;

    let explorer_actions = explorer.actions(&batch.states, batch_size, state_dim)?;
    validate_action_shape("explorer", &explorer_actions, batch_size, action_dim)?;

    let explorer_qs =
        current_critic.q_values(&batch.states, &explorer_actions, batch_size, state_dim)?;
    validate_q_shape("current_critic_explorer", &explorer_qs, batch_size)?;
    let explorer_objective = eac_explorer_objective(&explorer_qs)?.value;

    Ok(EacSacBatchOutput {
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
                _ => "actions.action_dim",
            },
            expected: expected_action_dim,
            actual: actions.action_dim,
        });
    }

    Ok(())
}

fn validate_logp(
    name: &'static str,
    logp: &[Scalar],
    expected_batch: usize,
) -> Result<(), EacError> {
    if logp.len() != expected_batch {
        return Err(EacError::LengthMismatch {
            name,
            expected: expected_batch,
            actual: logp.len(),
        });
    }
    validate_finite_slice(name, logp)
}

fn validate_q_shape(
    _name: &'static str,
    qs: &QPairBatch,
    expected_batch: usize,
) -> Result<(), EacError> {
    qs.validate(expected_batch)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::stochastic::seeded_rng;
    use approx::assert_abs_diff_eq;

    #[derive(Clone)]
    struct FixedStochasticActor {
        actions: ActionBatch,
        logp: Vec<Scalar>,
    }

    impl StochasticPolicy for FixedStochasticActor {
        fn sample_actions_and_logp(
            &self,
            _states: &[Scalar],
            _batch: usize,
            _state_dim: usize,
        ) -> Result<(ActionBatch, Vec<Scalar>), EacError> {
            Ok((self.actions.clone(), self.logp.clone()))
        }
    }

    #[derive(Clone)]
    struct FixedExplorer {
        actions: ActionBatch,
    }

    impl DeterministicPolicy for FixedExplorer {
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

    fn base_config() -> EacSacConfig {
        EacSacConfig {
            gamma: 0.5,
            alpha: 0.2,
            beta: 0.2,
            tau: 0.005,
            explorer_probability: 0.3,
        }
    }

    #[test]
    fn sac_losses_hand_checkable_with_stub_backend() {
        let batch = batch_two_rows(vec![1.0, 1.0], vec![0.5, -1.0]);

        let actor = FixedStochasticActor {
            actions: ActionBatch {
                values: vec![0.5, 1.5],
                batch: 2,
                action_dim: 1,
            },
            logp: vec![-1.0, -0.5],
        };
        let explorer = FixedExplorer {
            actions: ActionBatch {
                values: vec![2.0, 1.0],
                batch: 2,
                action_dim: 1,
            },
        };

        let current_critic = LinearCritic::new(1.0, 3.0);
        let target_critic = LinearCritic::new(2.0, 4.0);

        let out = compute_eac_sac_losses(
            &batch,
            &actor,
            &explorer,
            &current_critic,
            &target_critic,
            &base_config(),
        )
        .expect("sac step should succeed");

        assert_abs_diff_eq!(out.targets.y[0], 1.85, epsilon = 1e-12);
        assert_abs_diff_eq!(out.targets.y[1], 0.8, epsilon = 1e-12);
        assert_abs_diff_eq!(out.critic_losses.loss_q1, 2.43125, epsilon = 1e-12);
        assert_abs_diff_eq!(out.critic_losses.loss_q2, 11.13125, epsilon = 1e-12);
        assert_abs_diff_eq!(out.actor_objective.score, 1.95, epsilon = 1e-12);
        assert_abs_diff_eq!(out.explorer_objective.score, 4.5, epsilon = 1e-12);
    }

    #[test]
    fn entropy_term_increases_target_for_negative_logp() {
        let batch = batch_two_rows(vec![1.0, 1.0], vec![0.0, 0.0]);
        let actor = FixedStochasticActor {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
            logp: vec![-1.0, -1.0],
        };
        let explorer = FixedExplorer {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
        };
        let current_critic = LinearCritic::new(0.0, 0.0);
        let target_critic = LinearCritic::new(1.0, 2.0);

        let mut cfg_low = base_config();
        cfg_low.alpha = 0.0;
        let out_low = compute_eac_sac_losses(
            &batch,
            &actor,
            &explorer,
            &current_critic,
            &target_critic,
            &cfg_low,
        )
        .expect("sac step should succeed");

        let mut cfg_high = base_config();
        cfg_high.alpha = 0.5;
        let out_high = compute_eac_sac_losses(
            &batch,
            &actor,
            &explorer,
            &current_critic,
            &target_critic,
            &cfg_high,
        )
        .expect("sac step should succeed");

        assert!(out_high.targets.y[0] > out_low.targets.y[0]);
        assert!(out_high.targets.y[1] > out_low.targets.y[1]);
    }

    #[test]
    fn terminal_rows_do_not_bootstrap() {
        let rewards = vec![3.0, -5.0];
        let batch = batch_two_rows(vec![0.0, 0.0], rewards.clone());
        let actor = FixedStochasticActor {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
            logp: vec![-1.0, -1.0],
        };
        let explorer = FixedExplorer {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
        };
        let current_critic = LinearCritic::new(0.0, 0.0);
        let target_critic = LinearCritic::new(1.0, 2.0);

        let out = compute_eac_sac_losses(
            &batch,
            &actor,
            &explorer,
            &current_critic,
            &target_critic,
            &base_config(),
        )
        .expect("sac step should succeed");

        assert_eq!(out.targets.y, rewards);
    }

    #[test]
    fn sac_actor_objective_uses_entropy_and_uncertainty() {
        let batch = batch_two_rows(vec![1.0, 1.0], vec![0.0, 0.0]);
        let actor = FixedStochasticActor {
            actions: ActionBatch {
                values: vec![0.5, 1.5],
                batch: 2,
                action_dim: 1,
            },
            logp: vec![-1.0, -0.5],
        };
        let explorer = FixedExplorer {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
        };
        let current_critic = LinearCritic::new(1.0, 3.0);
        let target_critic = LinearCritic::new(0.0, 0.0);

        let out = compute_eac_sac_losses(
            &batch,
            &actor,
            &explorer,
            &current_critic,
            &target_critic,
            &base_config(),
        )
        .expect("sac step should succeed");

        assert_abs_diff_eq!(out.actor_objective.score, 1.95, epsilon = 1e-12);
    }

    #[test]
    fn explorer_objective_uses_max_q() {
        let batch = batch_two_rows(vec![1.0, 1.0], vec![0.0, 0.0]);
        let actor = FixedStochasticActor {
            actions: ActionBatch {
                values: vec![0.5, 1.5],
                batch: 2,
                action_dim: 1,
            },
            logp: vec![-1.0, -0.5],
        };
        let explorer = FixedExplorer {
            actions: ActionBatch {
                values: vec![2.0, 1.0],
                batch: 2,
                action_dim: 1,
            },
        };
        let current_critic = LinearCritic::new(1.0, 3.0);
        let target_critic = LinearCritic::new(0.0, 0.0);

        let out = compute_eac_sac_losses(
            &batch,
            &actor,
            &explorer,
            &current_critic,
            &target_critic,
            &base_config(),
        )
        .expect("sac step should succeed");

        assert_abs_diff_eq!(out.explorer_objective.score, 4.5, epsilon = 1e-12);
    }

    #[test]
    fn logp_length_mismatch_rejected() {
        let batch = batch_two_rows(vec![1.0, 1.0], vec![0.0, 0.0]);
        let actor = FixedStochasticActor {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
            logp: vec![-1.0],
        };
        let explorer = FixedExplorer {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
        };
        let critic = LinearCritic::new(0.0, 0.0);

        let result =
            compute_eac_sac_losses(&batch, &actor, &explorer, &critic, &critic, &base_config());
        assert_eq!(
            result,
            Err(EacError::LengthMismatch {
                name: "next_logp",
                expected: 2,
                actual: 1,
            })
        );
    }

    #[test]
    fn invalid_alpha_rejected() {
        let mut cfg = base_config();
        cfg.alpha = -0.1;

        let batch = batch_two_rows(vec![1.0, 1.0], vec![0.0, 0.0]);
        let actor = FixedStochasticActor {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
            logp: vec![-1.0, -1.0],
        };
        let explorer = FixedExplorer {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
        };
        let critic = LinearCritic::new(0.0, 0.0);

        let result = compute_eac_sac_losses(&batch, &actor, &explorer, &critic, &critic, &cfg);
        assert_eq!(
            result,
            Err(EacError::InvalidNonnegative {
                name: "alpha",
                value: -0.1,
            })
        );
    }

    #[test]
    fn deterministic_environment_mixing_with_seed() {
        let states = vec![0.0, 1.0, 2.0];
        let actor = FixedStochasticActor {
            actions: ActionBatch {
                values: vec![1.0, 1.0, 1.0],
                batch: 3,
                action_dim: 1,
            },
            logp: vec![-1.0, -1.0, -1.0],
        };
        let explorer = FixedExplorer {
            actions: ActionBatch {
                values: vec![2.0, 2.0, 2.0],
                batch: 3,
                action_dim: 1,
            },
        };

        let mut r1 = seeded_rng(123);
        let mut r2 = seeded_rng(123);

        let a =
            select_eac_sac_environment_actions(&mut r1, &states, 3, 1, 1, &actor, &explorer, 0.4)
                .expect("mixing should succeed");
        let b =
            select_eac_sac_environment_actions(&mut r2, &states, 3, 1, 1, &actor, &explorer, 0.4)
                .expect("mixing should succeed");

        assert_eq!(a, b);
    }

    #[test]
    fn numeric_stability_extreme_logp() {
        let batch = batch_two_rows(vec![1.0, 1.0], vec![0.0, 0.0]);
        let actor = FixedStochasticActor {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
            logp: vec![-Scalar::MAX, -1.0],
        };
        let explorer = FixedExplorer {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
        };

        let current = LinearCritic::new(0.0, 0.0);
        let target = LinearCritic::new(1.0, 2.0);

        let mut cfg = base_config();
        cfg.alpha = Scalar::MAX;

        let result = compute_eac_sac_losses(&batch, &actor, &explorer, &current, &target, &cfg);
        assert_eq!(
            result,
            Err(EacError::NonFiniteValue {
                name: "sac_entropy_adjusted",
                index: 0,
            })
        );
    }

    #[test]
    fn tolerance_correctness_decimal_entropy() {
        let batch = batch_two_rows(vec![1.0, 0.5], vec![0.2, -0.1]);
        let actor = FixedStochasticActor {
            actions: ActionBatch {
                values: vec![0.3, 0.6],
                batch: 2,
                action_dim: 1,
            },
            logp: vec![-0.4, -0.7],
        };
        let explorer = FixedExplorer {
            actions: ActionBatch {
                values: vec![0.0, 0.0],
                batch: 2,
                action_dim: 1,
            },
        };
        let current = LinearCritic::new(0.0, 0.0);
        let target = LinearCritic::new(1.0, 2.0);

        let mut cfg = base_config();
        cfg.gamma = 0.33;
        cfg.alpha = 0.15;

        let out = compute_eac_sac_losses(&batch, &actor, &explorer, &current, &target, &cfg)
            .expect("sac step should succeed");

        assert_abs_diff_eq!(out.targets.y[0], 0.6488, epsilon = 1e-12);
        assert_abs_diff_eq!(out.targets.y[1], 0.181325, epsilon = 1e-12);
    }
}

#[cfg(all(test, feature = "proptest"))]
mod property_tests {
    use std::cell::RefCell;

    use super::*;
    use crate::stochastic::seeded_rng;
    use proptest::prelude::*;

    #[derive(Clone)]
    struct FixedStochasticActor {
        actions: Vec<Scalar>,
        logp: Vec<Scalar>,
        batch: usize,
    }

    impl StochasticPolicy for FixedStochasticActor {
        fn sample_actions_and_logp(
            &self,
            _states: &[Scalar],
            _batch: usize,
            _state_dim: usize,
        ) -> Result<(ActionBatch, Vec<Scalar>), EacError> {
            Ok((
                ActionBatch {
                    values: self.actions.clone(),
                    batch: self.batch,
                    action_dim: 1,
                },
                self.logp.clone(),
            ))
        }
    }

    #[derive(Clone)]
    struct FixedExplorer {
        actions: Vec<Scalar>,
        batch: usize,
    }

    impl DeterministicPolicy for FixedExplorer {
        fn actions(
            &self,
            _states: &[Scalar],
            _batch: usize,
            _state_dim: usize,
        ) -> Result<ActionBatch, EacError> {
            Ok(ActionBatch {
                values: self.actions.clone(),
                batch: self.batch,
                action_dim: 1,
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
                let idx = row * actions.action_dim;
                q.push(actions.values[idx] + self.bias);
            }
            Ok(QPairBatch {
                q1: q.clone(),
                q2: q,
            })
        }
    }

    struct DualBiasCritic {
        q1_bias: Scalar,
        q2_bias: Scalar,
    }

    impl TwinCritic for DualBiasCritic {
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

    fn cfg(gamma: Scalar, alpha: Scalar, beta: Scalar) -> EacSacConfig {
        EacSacConfig {
            gamma,
            alpha,
            beta,
            tau: 0.01,
            explorer_probability: 0.5,
        }
    }

    proptest! {
        #[test]
        fn if_gamma_zero_sac_targets_equal_rewards(
            rows in proptest::collection::vec((-1e4f64..1e4f64, 0.0f64..=1.0f64), 1..32),
        ) {
            let rewards: Vec<Scalar> = rows.iter().map(|(r, _)| *r).collect();
            let masks: Vec<Scalar> = rows.iter().map(|(_, m)| *m).collect();
            let n = rewards.len();
            let batch = mk_batch(rewards.clone(), masks);

            let actor = FixedStochasticActor { actions: vec![0.0; n], logp: vec![-0.5; n], batch: n };
            let explorer = FixedExplorer { actions: vec![1.0; n], batch: n };
            let critic = EqualCritic { bias: 2.0, last_actions: RefCell::new(None) };

            let out = compute_eac_sac_losses(&batch, &actor, &explorer, &critic, &critic, &cfg(0.0, 0.2, 0.1))
                .expect("sac step should succeed");

            prop_assert_eq!(out.targets.y, rewards);
        }

        #[test]
        fn if_masks_zero_sac_targets_equal_rewards(
            rewards in proptest::collection::vec(-1e4f64..1e4f64, 1..32),
            gamma in 0.0f64..=1.0f64,
        ) {
            let n = rewards.len();
            let batch = mk_batch(rewards.clone(), vec![0.0; n]);

            let actor = FixedStochasticActor { actions: vec![0.0; n], logp: vec![-0.5; n], batch: n };
            let explorer = FixedExplorer { actions: vec![1.0; n], batch: n };
            let critic = EqualCritic { bias: 2.0, last_actions: RefCell::new(None) };

            let out = compute_eac_sac_losses(&batch, &actor, &explorer, &critic, &critic, &cfg(gamma, 0.2, 0.1))
                .expect("sac step should succeed");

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

            let actor = FixedStochasticActor { actions: vec![0.2; n], logp: vec![-0.3; n], batch: n };
            let explorer = FixedExplorer { actions: vec![0.1; n], batch: n };
            let current = EqualCritic { bias: 0.5, last_actions: RefCell::new(None) };
            let target = EqualCritic { bias: 1.0, last_actions: RefCell::new(None) };

            let out = compute_eac_sac_losses(&batch, &actor, &explorer, &current, &target, &cfg(0.9, 0.2, 0.1))
                .expect("sac step should succeed");

            prop_assert!(out.critic_losses.loss_q1 >= 0.0);
            prop_assert!(out.critic_losses.loss_q2 >= 0.0);
        }

        #[test]
        fn fixed_negative_logp_higher_alpha_increases_target(
            rows in proptest::collection::vec((-100.0f64..100.0f64, 0.0f64..=1.0f64), 1..24),
        ) {
            let rewards: Vec<Scalar> = rows.iter().map(|(r, _)| *r).collect();
            let masks: Vec<Scalar> = rows.iter().map(|(_, m)| *m).collect();
            let n = rewards.len();
            let batch = mk_batch(rewards, masks);

            let actor = FixedStochasticActor { actions: vec![0.0; n], logp: vec![-0.7; n], batch: n };
            let explorer = FixedExplorer { actions: vec![0.0; n], batch: n };
            let critic = EqualCritic { bias: 2.0, last_actions: RefCell::new(None) };

            let low = compute_eac_sac_losses(&batch, &actor, &explorer, &critic, &critic, &cfg(0.9, 0.1, 0.2))
                .expect("sac step should succeed");
            let high = compute_eac_sac_losses(&batch, &actor, &explorer, &critic, &critic, &cfg(0.9, 0.8, 0.2))
                .expect("sac step should succeed");

            for (a, b) in low.targets.y.iter().zip(high.targets.y.iter()) {
                prop_assert!(*b + 1e-10 >= *a);
            }
        }

        #[test]
        fn fixed_qs_and_logp_higher_beta_cannot_increase_actor_score(
            rewards in proptest::collection::vec(-10.0f64..10.0f64, 1..24),
        ) {
            let n = rewards.len();
            let batch = mk_batch(rewards, vec![1.0; n]);
            let actor = FixedStochasticActor { actions: vec![0.3; n], logp: vec![-0.2; n], batch: n };
            let explorer = FixedExplorer { actions: vec![0.3; n], batch: n };
            let current = DualBiasCritic { q1_bias: 1.0, q2_bias: 3.0 };
            let target = DualBiasCritic { q1_bias: 0.0, q2_bias: 0.0 };

            let low = compute_eac_sac_losses(&batch, &actor, &explorer, &current, &target, &cfg(0.9, 0.3, 0.1))
                .expect("sac step should succeed");
            let high = compute_eac_sac_losses(&batch, &actor, &explorer, &current, &target, &cfg(0.9, 0.3, 0.9))
                .expect("sac step should succeed");

            prop_assert!(high.actor_objective.score <= low.actor_objective.score + 1e-10);
        }

        #[test]
        fn p_zero_and_one_use_expected_policy(
            n in 1usize..32,
            seed in any::<u64>(),
        ) {
            let states: Vec<Scalar> = (0..n).map(|i| i as Scalar).collect();
            let actor = FixedStochasticActor { actions: vec![1.0; n], logp: vec![-0.1; n], batch: n };
            let explorer = FixedExplorer { actions: vec![2.0; n], batch: n };

            let mut rng_a = seeded_rng(seed);
            let mut rng_b = seeded_rng(seed);

            let a = select_eac_sac_environment_actions(&mut rng_a, &states, n, 1, 1, &actor, &explorer, 0.0)
                .expect("selection should succeed");
            let b = select_eac_sac_environment_actions(&mut rng_b, &states, n, 1, 1, &actor, &explorer, 1.0)
                .expect("selection should succeed");

            prop_assert_eq!(a.actions.values, vec![1.0; n]);
            prop_assert!(a.used_explorer.iter().all(|&u| !u));
            prop_assert_eq!(b.actions.values, vec![2.0; n]);
            prop_assert!(b.used_explorer.iter().all(|&u| u));
        }
    }
}
