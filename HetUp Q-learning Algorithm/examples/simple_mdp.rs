use hetup_q::runner::{run_training, EnvStep, RunnerConfig, TabularEnv};
use hetup_q::{
    ActionId, ActionLayout, HetUpAgent, HetUpError, LearningParams, OptimalActions, StateId,
};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

struct SimpleChainEnv {
    state: StateId,
}

impl SimpleChainEnv {
    fn new() -> Self {
        Self { state: 0 }
    }
}

impl TabularEnv for SimpleChainEnv {
    fn reset(&mut self) -> Result<StateId, HetUpError> {
        self.state = 0;
        Ok(self.state)
    }

    fn step(&mut self, action: ActionId) -> Result<EnvStep, HetUpError> {
        match self.state {
            0 => {
                self.state = 1;
                let reward = if action == 0 { 1.0 } else { 0.0 };
                Ok(EnvStep {
                    reward,
                    next_state: 1,
                    done: false,
                })
            }
            _ => Ok(EnvStep {
                reward: 2.0,
                next_state: 1,
                done: true,
            }),
        }
    }
}

fn main() -> Result<(), HetUpError> {
    let layout = ActionLayout {
        actions_per_state: vec![2, 2],
    };
    let optimal = OptimalActions {
        actions: vec![vec![0], vec![1]],
    };
    let mut agent = HetUpAgent::new(
        layout,
        LearningParams {
            alpha: 0.1,
            gamma: 0.9,
            epsilon: 0.1,
        },
        optimal,
    )?;

    let mut env = SimpleChainEnv::new();
    let mut rng = ChaCha8Rng::seed_from_u64(42);
    let reports = run_training(
        &mut env,
        &mut agent,
        &RunnerConfig {
            episodes: 5,
            max_steps_per_episode: 5,
            collect_step_reports: false,
        },
        &mut rng,
    )?;
    println!("episodes_run={}", reports.len());
    Ok(())
}
