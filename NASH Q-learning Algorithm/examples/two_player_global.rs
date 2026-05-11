use nashq::{
    GameSpec, LearningRateSchedule, NashQLearner, PureEquilibriumMode, PureEquilibriumScanner,
    TransitionSample,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let spec = GameSpec::new(2, 1, vec![2, 2], 0.9, 1e-10)?;
    let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
    let schedule = LearningRateSchedule::Constant(0.3);
    let mut learner = NashQLearner::with_zero_q(spec, solver, schedule)?;

    {
        let q = learner.q_mut_checked();
        q.set(0, 0, 0, 4.0)?;
        q.set(0, 0, 1, 1.0)?;
        q.set(0, 0, 2, 2.0)?;
        q.set(0, 0, 3, 0.5)?;
        q.set(1, 0, 0, 3.5)?;
        q.set(1, 0, 1, 1.0)?;
        q.set(1, 0, 2, 1.5)?;
        q.set(1, 0, 3, 0.0)?;
    }

    let sample = TransitionSample {
        state: 0,
        joint_action: vec![0, 0],
        rewards: vec![1.0, 1.2],
        next_state: 0,
    };
    let outcome = learner.update(&sample)?;
    println!(
        "alpha={}, selected={:?}, payoffs={:?}",
        outcome.alpha, outcome.equilibrium.selected_joint_action_index, outcome.equilibrium.payoffs
    );
    Ok(())
}
