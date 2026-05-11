use rand::Rng;

use crate::action_policy::epsilon_greedy_action;
use crate::core_types::{ActionId, HetUpError, StateId, StepReport, Transition};
use crate::hetup_tabular::HetUpAgent;

/// One environment step output.
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnvStep {
    pub reward: f64,
    pub next_state: StateId,
    pub done: bool,
}

/// Minimal tabular environment interface for training loops.
pub trait TabularEnv {
    fn reset(&mut self) -> Result<StateId, HetUpError>;
    fn step(&mut self, action: ActionId) -> Result<EnvStep, HetUpError>;
}

/// Episode/training loop config.
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunnerConfig {
    pub episodes: usize,
    pub max_steps_per_episode: usize,
    pub collect_step_reports: bool,
}

/// Per-episode output.
#[derive(Debug, Clone, PartialEq)]
pub struct EpisodeReport {
    pub total_reward: f64,
    pub steps: usize,
    pub done: bool,
    pub step_reports: Vec<StepReport>,
}

fn validate_runner_config(config: &RunnerConfig) -> Result<(), HetUpError> {
    if config.episodes == 0 {
        return Err(HetUpError::InvalidParameter);
    }
    if config.max_steps_per_episode == 0 {
        return Err(HetUpError::InvalidParameter);
    }
    Ok(())
}

/// Run one episode.
pub fn run_episode<E, R>(
    env: &mut E,
    agent: &mut HetUpAgent,
    config: &RunnerConfig,
    rng: &mut R,
) -> Result<EpisodeReport, HetUpError>
where
    E: TabularEnv,
    R: Rng + ?Sized,
{
    validate_runner_config(config)?;

    let mut state = env.reset()?;
    let mut total_reward = 0.0;
    let mut steps = 0usize;
    let mut done = false;
    let mut step_reports = Vec::new();

    for _ in 0..config.max_steps_per_episode {
        let action = epsilon_greedy_action(&agent.q1, &agent.q2, state, agent.params.epsilon, rng)?;
        let env_step = env.step(action)?;
        let transition = Transition {
            state,
            action,
            reward: env_step.reward,
            next_state: env_step.next_state,
            done: env_step.done,
        };
        let report = agent.update(transition, rng)?;

        total_reward += env_step.reward;
        steps += 1;
        if config.collect_step_reports {
            step_reports.push(report);
        }

        if env_step.done {
            done = true;
            break;
        }
        state = env_step.next_state;
    }

    Ok(EpisodeReport {
        total_reward,
        steps,
        done,
        step_reports,
    })
}

/// Run multiple episodes.
pub fn run_training<E, R>(
    env: &mut E,
    agent: &mut HetUpAgent,
    config: &RunnerConfig,
    rng: &mut R,
) -> Result<Vec<EpisodeReport>, HetUpError>
where
    E: TabularEnv,
    R: Rng + ?Sized,
{
    validate_runner_config(config)?;
    let mut reports = Vec::with_capacity(config.episodes);
    for _ in 0..config.episodes {
        reports.push(run_episode(env, agent, config, rng)?);
    }
    Ok(reports)
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    use super::*;
    use crate::core_types::{ActionLayout, LearningParams, OptimalActions};
    use crate::q_table::QTable;

    struct TwoStepEnv {
        state: StateId,
    }

    impl TwoStepEnv {
        fn new() -> Self {
            Self { state: 0 }
        }
    }

    impl TabularEnv for TwoStepEnv {
        fn reset(&mut self) -> Result<StateId, HetUpError> {
            self.state = 0;
            Ok(self.state)
        }

        fn step(&mut self, _action: ActionId) -> Result<EnvStep, HetUpError> {
            let out = if self.state == 0 {
                self.state = 1;
                EnvStep {
                    reward: 1.0,
                    next_state: 1,
                    done: false,
                }
            } else {
                EnvStep {
                    reward: 2.0,
                    next_state: 1,
                    done: true,
                }
            };
            Ok(out)
        }
    }

    struct NonTerminalEnv {
        state: StateId,
    }

    impl NonTerminalEnv {
        fn new() -> Self {
            Self { state: 0 }
        }
    }

    impl TabularEnv for NonTerminalEnv {
        fn reset(&mut self) -> Result<StateId, HetUpError> {
            self.state = 0;
            Ok(self.state)
        }

        fn step(&mut self, _action: ActionId) -> Result<EnvStep, HetUpError> {
            Ok(EnvStep {
                reward: 1.0,
                next_state: self.state,
                done: false,
            })
        }
    }

    struct GreedyCheckEnv {
        last_action: Option<ActionId>,
        done: bool,
    }

    impl GreedyCheckEnv {
        fn new() -> Self {
            Self {
                last_action: None,
                done: false,
            }
        }
    }

    impl TabularEnv for GreedyCheckEnv {
        fn reset(&mut self) -> Result<StateId, HetUpError> {
            self.last_action = None;
            self.done = false;
            Ok(0)
        }

        fn step(&mut self, action: ActionId) -> Result<EnvStep, HetUpError> {
            self.last_action = Some(action);
            self.done = true;
            Ok(EnvStep {
                reward: if action == 0 { 1.0 } else { 0.0 },
                next_state: 0,
                done: true,
            })
        }
    }

    struct NonFiniteRewardEnv;

    impl TabularEnv for NonFiniteRewardEnv {
        fn reset(&mut self) -> Result<StateId, HetUpError> {
            Ok(0)
        }

        fn step(&mut self, _action: ActionId) -> Result<EnvStep, HetUpError> {
            Ok(EnvStep {
                reward: f64::NAN,
                next_state: 0,
                done: true,
            })
        }
    }

    struct FixedLengthLargeRewardEnv {
        steps_left: usize,
        reward: f64,
    }

    impl FixedLengthLargeRewardEnv {
        fn new(n_steps: usize, reward: f64) -> Self {
            Self {
                steps_left: n_steps,
                reward,
            }
        }
    }

    impl TabularEnv for FixedLengthLargeRewardEnv {
        fn reset(&mut self) -> Result<StateId, HetUpError> {
            Ok(0)
        }

        fn step(&mut self, _action: ActionId) -> Result<EnvStep, HetUpError> {
            if self.steps_left == 0 {
                return Ok(EnvStep {
                    reward: 0.0,
                    next_state: 0,
                    done: true,
                });
            }
            self.steps_left -= 1;
            Ok(EnvStep {
                reward: self.reward,
                next_state: 0,
                done: self.steps_left == 0,
            })
        }
    }

    fn default_layout() -> ActionLayout {
        ActionLayout {
            actions_per_state: vec![2, 2],
        }
    }

    fn default_params(epsilon: f64) -> LearningParams {
        LearningParams {
            alpha: 0.1,
            gamma: 0.9,
            epsilon,
        }
    }

    fn default_optimal_actions() -> OptimalActions {
        OptimalActions {
            actions: vec![vec![0], vec![1]],
        }
    }

    fn default_config() -> RunnerConfig {
        RunnerConfig {
            episodes: 1,
            max_steps_per_episode: 10,
            collect_step_reports: true,
        }
    }

    #[test]
    fn single_episode_terminal_hand_checkable() {
        let mut agent = HetUpAgent::new(
            default_layout(),
            default_params(0.0),
            default_optimal_actions(),
        )
        .expect("agent");

        let mut env = TwoStepEnv::new();
        let mut rng = ChaCha8Rng::seed_from_u64(7);
        let report =
            run_episode(&mut env, &mut agent, &default_config(), &mut rng).expect("episode");
        assert_eq!(report.steps, 2);
        assert!(report.done);
        assert!((report.total_reward - 3.0).abs() < 1e-12);
    }

    #[test]
    fn max_steps_stops_nonterminal_env() {
        let mut agent = HetUpAgent::new(
            default_layout(),
            default_params(0.0),
            default_optimal_actions(),
        )
        .expect("agent");
        let mut env = NonTerminalEnv::new();
        let mut rng = ChaCha8Rng::seed_from_u64(8);
        let config = RunnerConfig {
            episodes: 1,
            max_steps_per_episode: 3,
            collect_step_reports: true,
        };
        let report = run_episode(&mut env, &mut agent, &config, &mut rng).expect("episode");
        assert_eq!(report.steps, 3);
        assert!(!report.done);
        assert_eq!(report.step_reports.len(), 3);
    }

    #[test]
    fn epsilon_zero_runner_uses_greedy() {
        let layout = ActionLayout {
            actions_per_state: vec![2],
        };
        let q1 = QTable::from_values(layout.clone(), vec![vec![10.0, 0.0]]).expect("q1");
        let q2 = QTable::from_values(layout, vec![vec![10.0, 0.0]]).expect("q2");
        let mut agent = HetUpAgent::with_tables(
            q1,
            q2,
            LearningParams {
                alpha: 0.1,
                gamma: 0.0,
                epsilon: 0.0,
            },
            OptimalActions {
                actions: vec![vec![0]],
            },
        )
        .expect("agent");

        let mut env = GreedyCheckEnv::new();
        let mut rng = ChaCha8Rng::seed_from_u64(9);
        let report = run_episode(
            &mut env,
            &mut agent,
            &RunnerConfig {
                episodes: 1,
                max_steps_per_episode: 5,
                collect_step_reports: false,
            },
            &mut rng,
        )
        .expect("episode");
        assert_eq!(env.last_action, Some(0));
        assert_eq!(report.steps, 1);
        assert!(report.done);
    }

    #[test]
    fn invalid_config_zero_episodes() {
        let mut agent = HetUpAgent::new(
            default_layout(),
            default_params(0.0),
            default_optimal_actions(),
        )
        .expect("agent");
        let mut env = TwoStepEnv::new();
        let mut rng = ChaCha8Rng::seed_from_u64(10);
        let config = RunnerConfig {
            episodes: 0,
            max_steps_per_episode: 10,
            collect_step_reports: false,
        };
        let err = run_training(&mut env, &mut agent, &config, &mut rng)
            .expect_err("zero episodes should error");
        assert_eq!(err, HetUpError::InvalidParameter);
    }

    #[test]
    fn invalid_config_zero_max_steps() {
        let mut agent = HetUpAgent::new(
            default_layout(),
            default_params(0.0),
            default_optimal_actions(),
        )
        .expect("agent");
        let mut env = TwoStepEnv::new();
        let mut rng = ChaCha8Rng::seed_from_u64(11);
        let config = RunnerConfig {
            episodes: 1,
            max_steps_per_episode: 0,
            collect_step_reports: false,
        };
        let err = run_episode(&mut env, &mut agent, &config, &mut rng)
            .expect_err("zero max steps should error");
        assert_eq!(err, HetUpError::InvalidParameter);
    }

    #[test]
    fn environment_nonfinite_reward_errors() {
        let mut agent = HetUpAgent::new(
            ActionLayout {
                actions_per_state: vec![2],
            },
            LearningParams {
                alpha: 0.1,
                gamma: 0.9,
                epsilon: 0.0,
            },
            OptimalActions {
                actions: vec![vec![0]],
            },
        )
        .expect("agent");
        let mut env = NonFiniteRewardEnv;
        let mut rng = ChaCha8Rng::seed_from_u64(12);
        let err = run_episode(
            &mut env,
            &mut agent,
            &RunnerConfig {
                episodes: 1,
                max_steps_per_episode: 5,
                collect_step_reports: false,
            },
            &mut rng,
        )
        .expect_err("non-finite env reward should error");
        assert_eq!(err, HetUpError::InvalidFloat);
    }

    #[test]
    fn dimension_mismatch_from_agent_surfaces() {
        let layout = ActionLayout {
            actions_per_state: vec![2],
        };
        let mut agent = HetUpAgent::new(
            layout.clone(),
            LearningParams {
                alpha: 0.1,
                gamma: 0.9,
                epsilon: 0.0,
            },
            OptimalActions {
                actions: vec![vec![0]],
            },
        )
        .expect("agent");
        // Corrupt the agent layout compatibility intentionally.
        agent.q2 = QTable::zeros(ActionLayout {
            actions_per_state: vec![3],
        })
        .expect("corrupt q2");

        let mut env = GreedyCheckEnv::new();
        let mut rng = ChaCha8Rng::seed_from_u64(13);
        let err = run_episode(
            &mut env,
            &mut agent,
            &RunnerConfig {
                episodes: 1,
                max_steps_per_episode: 5,
                collect_step_reports: false,
            },
            &mut rng,
        )
        .expect_err("dimension mismatch should surface");
        assert_eq!(err, HetUpError::DimensionMismatch);
    }

    #[test]
    fn deterministic_training_replay() {
        let mut agent_a = HetUpAgent::new(
            default_layout(),
            default_params(0.2),
            default_optimal_actions(),
        )
        .expect("agent a");
        let mut agent_b = HetUpAgent::new(
            default_layout(),
            default_params(0.2),
            default_optimal_actions(),
        )
        .expect("agent b");
        let mut env_a = TwoStepEnv::new();
        let mut env_b = TwoStepEnv::new();
        let mut rng_a = ChaCha8Rng::seed_from_u64(2026);
        let mut rng_b = ChaCha8Rng::seed_from_u64(2026);
        let config = RunnerConfig {
            episodes: 4,
            max_steps_per_episode: 10,
            collect_step_reports: true,
        };
        let reports_a =
            run_training(&mut env_a, &mut agent_a, &config, &mut rng_a).expect("training a");
        let reports_b =
            run_training(&mut env_b, &mut agent_b, &config, &mut rng_b).expect("training b");
        assert_eq!(reports_a, reports_b);
        assert_eq!(agent_a.q1, agent_b.q1);
        assert_eq!(agent_a.q2, agent_b.q2);
    }

    #[test]
    fn numeric_stability_total_reward() {
        let large = 1.0e307;
        let mut agent = HetUpAgent::new(
            ActionLayout {
                actions_per_state: vec![2],
            },
            LearningParams {
                alpha: 0.1,
                gamma: 0.0,
                epsilon: 0.0,
            },
            OptimalActions {
                actions: vec![vec![0]],
            },
        )
        .expect("agent");
        let mut env = FixedLengthLargeRewardEnv::new(2, large);
        let mut rng = ChaCha8Rng::seed_from_u64(14);
        let report = run_episode(
            &mut env,
            &mut agent,
            &RunnerConfig {
                episodes: 1,
                max_steps_per_episode: 5,
                collect_step_reports: false,
            },
            &mut rng,
        )
        .expect("episode");
        assert!(report.total_reward.is_finite());
        assert_abs_diff_eq!(report.total_reward, 2.0e307, epsilon = 1.0e295);
    }
}
