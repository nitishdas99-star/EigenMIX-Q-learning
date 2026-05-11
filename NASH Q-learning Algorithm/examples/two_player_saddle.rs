use nashq::{
    GameSpec, LearningRateSchedule, NashQLearner, PureEquilibriumMode, PureEquilibriumScanner,
    TransitionSample,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let spec = GameSpec::new(2, 1, vec![2, 2], 0.9, 1e-10)?;
    let solver = PureEquilibriumScanner::new(PureEquilibriumMode::Saddle);
    let schedule = LearningRateSchedule::Constant(0.25);
    let mut learner = NashQLearner::with_zero_q(spec, solver, schedule)?;

    // Example stage game with pure saddle at (Down, Right) -> index 3.
    {
        let q = learner.q_mut_checked();
        // Player 0
        q.set(0, 0, 0, 5.0)?;
        q.set(0, 0, 1, 0.0)?;
        q.set(0, 0, 2, 6.0)?;
        q.set(0, 0, 3, 2.0)?;
        // Player 1
        q.set(1, 0, 0, 5.0)?;
        q.set(1, 0, 1, 6.0)?;
        q.set(1, 0, 2, 0.0)?;
        q.set(1, 0, 3, 2.0)?;
    }

    let sample = TransitionSample {
        state: 0,
        joint_action: vec![1, 1],
        rewards: vec![0.5, 0.5],
        next_state: 0,
    };
    let outcome = learner.update(&sample)?;
    println!(
        "alpha={}, selected={:?}, payoffs={:?}",
        outcome.alpha, outcome.equilibrium.selected_joint_action_index, outcome.equilibrium.payoffs
    );
    Ok(())
}
