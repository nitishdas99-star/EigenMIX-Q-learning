use eigenmix_qlearn::{
    ActionMask, EigenMixConfig, RewardModel, TransitionModel, train_eigenmix_qlearning,
};
use nalgebra::DMatrix;

struct GridReward;

impl RewardModel for GridReward {
    fn reward(&self, state: usize, action: usize) -> f64 {
        if state == action { 1.0 } else { 0.0 }
    }
}

struct GridTransition;

impl TransitionModel for GridTransition {
    fn next_state(&self, state: usize, action: usize) -> usize {
        (state + action) % 4
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let q0 = DMatrix::zeros(4, 4);
    let observations = DMatrix::from_row_slice(
        4,
        6,
        &[
            0.0, 1.0, 2.0, 0.5, 1.5, 2.5, //
            0.0, 1.0, 2.0, 0.5, 1.5, 2.5, //
            0.0, 1.0, 2.0, 0.5, 1.5, 2.5, //
            0.0, 1.0, 2.0, 0.5, 1.5, 2.5, //
        ],
    );
    let action_mask = ActionMask::new((0..4).map(|_| vec![true, true, true, true]).collect())?;
    let config = EigenMixConfig {
        components: 2,
        max_iterations: 25,
        ..EigenMixConfig::default()
    };

    let report = train_eigenmix_qlearning(
        &q0,
        &observations,
        &action_mask,
        &GridReward,
        &GridTransition,
        &config,
    )?;
    println!("iterations: {}", report.iterations);
    println!("converged: {}", report.converged);
    println!("policy: {:?}", report.policy);
    Ok(())
}
