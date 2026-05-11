use crate::core::{GameSpec, NashQError, TransitionSample};
use crate::equilibrium::{EquilibriumProfile, EquilibriumSolver};
use crate::operator::{apply_async_update, compute_targets};
use crate::schedule::{LearningRateSchedule, VisitCounters};
use crate::table::{QTables, encode_joint_action};

/// Detailed report returned from one successful learner update.
#[derive(Clone, Debug, PartialEq)]
pub struct UpdateReport {
    /// Encoded sampled joint action.
    pub joint_action_index: usize,
    /// Learning rate used for this update.
    pub alpha: f64,
    /// Equilibrium payoffs at `sample.next_state`.
    pub next_payoffs: Vec<f64>,
    /// Bellman sample targets per player.
    pub targets: Vec<f64>,
    /// Updated Q-values at `(sample.state, sample.joint_action)` per player.
    pub updated_values: Vec<f64>,
    /// Equilibrium selected while computing targets.
    pub equilibrium: EquilibriumProfile,
    /// Visit count after increment for sampled `(state, joint_action)`.
    pub visit_count: u64,
}

/// Stateful dense tabular Nash Q-learning learner.
#[derive(Clone, Debug)]
pub struct NashQLearner<S: EquilibriumSolver> {
    spec: GameSpec,
    q: QTables,
    solver: S,
    schedule: LearningRateSchedule,
    visits: VisitCounters,
}

impl<S: EquilibriumSolver> NashQLearner<S> {
    /// Builds a learner from caller-provided Q-tables.
    pub fn new(
        spec: GameSpec,
        q: QTables,
        solver: S,
        schedule: LearningRateSchedule,
    ) -> Result<Self, NashQError> {
        schedule.validate()?;
        validate_q_shape(&spec, &q)?;
        let visits = VisitCounters::zeros(&spec)?;
        Ok(Self {
            spec,
            q,
            solver,
            schedule,
            visits,
        })
    }

    /// Builds a learner with zero-initialized Q-tables.
    pub fn with_zero_q(
        spec: GameSpec,
        solver: S,
        schedule: LearningRateSchedule,
    ) -> Result<Self, NashQError> {
        let q = QTables::zeros(&spec)?;
        Self::new(spec, q, solver, schedule)
    }

    /// Applies one sampled transition update atomically.
    ///
    /// On failure this method leaves `self.q` and `self.visits` unchanged.
    pub fn update(&mut self, sample: &TransitionSample) -> Result<UpdateReport, NashQError> {
        sample.validate(&self.spec)?;
        let joint_action_index = encode_joint_action(&self.spec, &sample.joint_action)?;

        let targets_bundle = compute_targets(&self.spec, &self.q, &self.solver, sample)?;

        let visit_count_before = self
            .visits
            .get(&self.spec, sample.state, joint_action_index)?;
        let visit_count = visit_count_before
            .checked_add(1)
            .ok_or(NashQError::CounterOverflow)?;
        let alpha = self.schedule.rate_for_visit_count(visit_count)?;

        let mut q_candidate = self.q.clone();
        let updated_values = apply_async_update(
            &self.spec,
            &mut q_candidate,
            sample,
            joint_action_index,
            alpha,
            &targets_bundle.targets,
        )?;

        let mut visits_candidate = self.visits.clone();
        let applied_visit_count =
            visits_candidate.increment(&self.spec, sample.state, joint_action_index)?;

        self.q = q_candidate;
        self.visits = visits_candidate;

        Ok(UpdateReport {
            joint_action_index,
            alpha,
            next_payoffs: targets_bundle.next_payoffs,
            targets: targets_bundle.targets,
            updated_values,
            equilibrium: targets_bundle.equilibrium,
            visit_count: applied_visit_count,
        })
    }

    /// Returns immutable Q-table reference.
    #[must_use]
    pub fn q(&self) -> &QTables {
        &self.q
    }

    /// Returns mutable Q-table reference with invariant checks in debug builds.
    #[must_use]
    pub fn q_mut_checked(&mut self) -> &mut QTables {
        debug_assert!(validate_q_shape(&self.spec, &self.q).is_ok());
        &mut self.q
    }

    /// Returns immutable visit counters.
    #[must_use]
    pub fn visits(&self) -> &VisitCounters {
        &self.visits
    }

    /// Returns immutable game specification.
    #[must_use]
    pub fn spec(&self) -> &GameSpec {
        &self.spec
    }

    // Backward-compatible aliases used by existing examples/integration tests.
    /// Alias for `update`.
    pub fn step(&mut self, sample: &TransitionSample) -> Result<UpdateReport, NashQError> {
        self.update(sample)
    }

    /// Alias for `q`.
    #[must_use]
    pub fn qtables(&self) -> &QTables {
        self.q()
    }

    /// Alias for `q_mut_checked`.
    #[must_use]
    pub fn qtables_mut(&mut self) -> &mut QTables {
        self.q_mut_checked()
    }
}

fn validate_q_shape(spec: &GameSpec, q: &QTables) -> Result<(), NashQError> {
    let shape = q.shape();
    if shape.num_players != spec.num_players
        || shape.num_states != spec.num_states
        || shape.joint_action_count != spec.joint_action_count()
    {
        return Err(NashQError::DimensionMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::equilibrium::{PureEquilibriumMode, PureEquilibriumScanner};
    use approx::assert_abs_diff_eq;
    use proptest::prelude::*;

    fn spec_2p() -> GameSpec {
        GameSpec::new(2, 1, vec![2, 2], 0.9, 1e-10).expect("spec")
    }

    fn seeded_global_learner(
        schedule: LearningRateSchedule,
    ) -> NashQLearner<PureEquilibriumScanner> {
        let spec = spec_2p();
        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
        let mut learner =
            NashQLearner::with_zero_q(spec, solver, schedule).expect("with zero q should work");

        let q = learner.q_mut_checked();
        q.set(0, 0, 0, 5.0).expect("set");
        q.set(0, 0, 1, 0.0).expect("set");
        q.set(0, 0, 2, 1.0).expect("set");
        q.set(0, 0, 3, 2.0).expect("set");
        q.set(1, 0, 0, 4.0).expect("set");
        q.set(1, 0, 1, 3.0).expect("set");
        q.set(1, 0, 2, 0.0).expect("set");
        q.set(1, 0, 3, 2.0).expect("set");

        learner
    }

    fn standard_sample_2p() -> TransitionSample {
        TransitionSample {
            state: 0,
            joint_action: vec![0, 0],
            rewards: vec![1.0, 2.0],
            next_state: 0,
        }
    }

    #[test]
    fn with_zero_q_initializes_tables_and_visits() {
        let spec = spec_2p();
        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
        let schedule = LearningRateSchedule::Constant(0.5);
        let learner = NashQLearner::with_zero_q(spec.clone(), solver, schedule).expect("learner");

        let shape = learner.q().shape();
        assert_eq!(shape.num_players, spec.num_players);
        assert_eq!(shape.num_states, spec.num_states);
        assert_eq!(shape.joint_action_count, spec.joint_action_count());
        assert!(learner.q().data().iter().all(|v| *v == 0.0));

        for s in 0..spec.num_states {
            for j in 0..spec.joint_action_count() {
                let c = learner.visits().get(&spec, s, j).expect("counter get");
                assert_eq!(c, 0);
            }
        }
    }

    #[test]
    fn single_update_global_golden() {
        let mut learner = seeded_global_learner(LearningRateSchedule::Constant(0.5));
        let sample = standard_sample_2p();

        let report = learner.update(&sample).expect("update");
        assert_eq!(report.joint_action_index, 0);
        assert_eq!(report.visit_count, 1);
        assert_eq!(report.next_payoffs, vec![5.0, 4.0]);
        assert_abs_diff_eq!(report.targets[0], 5.5, epsilon = 1e-12);
        assert_abs_diff_eq!(report.targets[1], 5.6, epsilon = 1e-12);
        assert_abs_diff_eq!(report.updated_values[0], 5.25, epsilon = 1e-12);
        assert_abs_diff_eq!(report.updated_values[1], 4.8, epsilon = 1e-12);
        assert_eq!(report.equilibrium.selected_joint_action_index, Some(0));
    }

    #[test]
    fn inverse_visit_second_update_uses_half_rate() {
        let mut learner = seeded_global_learner(LearningRateSchedule::InverseVisit);
        let sample = standard_sample_2p();

        let first = learner.update(&sample).expect("first update");
        let second = learner.update(&sample).expect("second update");

        assert_abs_diff_eq!(first.alpha, 1.0, epsilon = 1e-12);
        assert_abs_diff_eq!(second.alpha, 0.5, epsilon = 1e-12);
        assert_eq!(second.visit_count, 2);
    }

    #[test]
    fn failed_update_does_not_increment_visits() {
        let spec = spec_2p();
        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::Saddle);
        let schedule = LearningRateSchedule::Constant(0.3);
        let mut learner = NashQLearner::with_zero_q(spec.clone(), solver, schedule).expect("ok");

        // This coordination-like game has no pure saddle under current scanner rule.
        let q = learner.q_mut_checked();
        q.set(0, 0, 0, 2.0).expect("set");
        q.set(0, 0, 1, 0.0).expect("set");
        q.set(0, 0, 2, 0.0).expect("set");
        q.set(0, 0, 3, 1.0).expect("set");
        q.set(1, 0, 0, 2.0).expect("set");
        q.set(1, 0, 1, 0.0).expect("set");
        q.set(1, 0, 2, 0.0).expect("set");
        q.set(1, 0, 3, 1.0).expect("set");

        let sample = standard_sample_2p();
        let err = learner.update(&sample).expect_err("should fail");
        assert_eq!(err, NashQError::NoEquilibriumFound);

        let count = learner.visits().get(&spec, 0, 0).expect("counter");
        assert_eq!(count, 0);
    }

    #[test]
    fn failed_update_invalid_sample_does_not_mutate() {
        let spec = spec_2p();
        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
        let schedule = LearningRateSchedule::Constant(0.3);
        let mut learner = NashQLearner::with_zero_q(spec.clone(), solver, schedule).expect("ok");

        let q_before = learner.q().clone();
        let visits_before = learner.visits().clone();

        let bad_sample = TransitionSample {
            state: 0,
            joint_action: vec![0], // wrong length
            rewards: vec![1.0, 2.0],
            next_state: 0,
        };

        let err = learner
            .update(&bad_sample)
            .expect_err("invalid sample should fail");
        assert_eq!(err, NashQError::DimensionMismatch);
        assert_eq!(*learner.q(), q_before);
        assert_eq!(*learner.visits(), visits_before);
    }

    #[test]
    fn one_player_update_matches_q_learning_max() {
        let spec = GameSpec::new(1, 1, vec![3], 0.9, 1e-10).expect("spec");
        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
        let schedule = LearningRateSchedule::Constant(1.0);
        let mut learner = NashQLearner::with_zero_q(spec.clone(), solver, schedule).expect("ok");

        let q = learner.q_mut_checked();
        q.set(0, 0, 0, 1.0).expect("set");
        q.set(0, 0, 1, 5.0).expect("set");
        q.set(0, 0, 2, 2.0).expect("set");

        let sample = TransitionSample {
            state: 0,
            joint_action: vec![2],
            rewards: vec![3.0],
            next_state: 0,
        };

        let report = learner.update(&sample).expect("update");
        assert_eq!(report.equilibrium.selected_joint_action_index, Some(1));
        assert_abs_diff_eq!(report.updated_values[0], 3.0 + 0.9 * 5.0, epsilon = 1e-12);
    }

    #[test]
    fn update_report_contains_selected_equilibrium() {
        let mut learner = seeded_global_learner(LearningRateSchedule::Constant(0.5));
        let report = learner.update(&standard_sample_2p()).expect("update");
        assert_eq!(report.equilibrium.selected_joint_action_index, Some(0));
        assert_eq!(report.equilibrium.state, 0);
    }

    #[test]
    fn deterministic_repeated_runs_same_samples() {
        let schedule = LearningRateSchedule::InverseVisit;
        let mut learner_a = seeded_global_learner(schedule.clone());
        let mut learner_b = seeded_global_learner(schedule);

        let samples = vec![
            TransitionSample {
                state: 0,
                joint_action: vec![0, 0],
                rewards: vec![1.0, 2.0],
                next_state: 0,
            },
            TransitionSample {
                state: 0,
                joint_action: vec![1, 0],
                rewards: vec![0.5, 0.25],
                next_state: 0,
            },
            TransitionSample {
                state: 0,
                joint_action: vec![0, 1],
                rewards: vec![0.0, 1.0],
                next_state: 0,
            },
        ];

        for sample in &samples {
            let _ = learner_a.update(sample).expect("update a");
            let _ = learner_b.update(sample).expect("update b");
        }

        assert_eq!(learner_a.q(), learner_b.q());
        assert_eq!(learner_a.visits(), learner_b.visits());
    }

    #[test]
    fn constructor_rejects_mismatched_q_spec() {
        let spec = spec_2p();
        let q_from_other_spec =
            QTables::zeros(&GameSpec::new(2, 2, vec![2, 2], 0.9, 1e-10).expect("spec")).expect("q");
        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
        let schedule = LearningRateSchedule::Constant(0.5);

        let result = NashQLearner::new(spec, q_from_other_spec, solver, schedule);
        assert!(matches!(result, Err(NashQError::DimensionMismatch)));
    }

    proptest! {
        #[test]
        fn prop_successful_update_count_equals_visit_count_sum(steps in 1usize..40) {
            let spec = GameSpec::new(1, 3, vec![2], 0.9, 1e-10).expect("spec");
            let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
            let schedule = LearningRateSchedule::InverseVisit;
            let mut learner = NashQLearner::with_zero_q(spec.clone(), solver, schedule).expect("ok");

            let mut successes = 0usize;
            for t in 0..steps {
                let sample = TransitionSample {
                    state: t % spec.num_states,
                    joint_action: vec![t % spec.action_counts[0]],
                    rewards: vec![t as f64 * 0.01],
                    next_state: (t + 1) % spec.num_states,
                };
                if learner.update(&sample).is_ok() {
                    successes += 1;
                }
            }

            let mut total_visits = 0u64;
            for s in 0..spec.num_states {
                for j in 0..spec.joint_action_count() {
                    total_visits += learner.visits().get(&spec, s, j).expect("counter");
                }
            }
            prop_assert_eq!(total_visits as usize, successes);
        }

        #[test]
        fn prop_failed_updates_leave_state_unchanged(a0 in 1usize..4, a1 in 1usize..4) {
            let spec = GameSpec::new(2, 1, vec![a0, a1], 0.9, 1e-10).expect("spec");
            let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
            let schedule = LearningRateSchedule::Constant(0.5);
            let mut learner = NashQLearner::with_zero_q(spec.clone(), solver, schedule).expect("ok");

            let q_before = learner.q().clone();
            let visits_before = learner.visits().clone();

            let bad_sample = TransitionSample {
                state: 0,
                joint_action: vec![0], // wrong dimension forces failure
                rewards: vec![1.0, 1.0],
                next_state: 0,
            };

            let _ = learner.update(&bad_sample);
            prop_assert_eq!(learner.q(), &q_before);
            prop_assert_eq!(learner.visits(), &visits_before);
        }

        #[test]
        fn prop_deterministic_solver_same_samples_same_q_table(
            rewards in proptest::collection::vec(-1.0f64..1.0f64, 1..20),
        ) {
            let spec = GameSpec::new(1, 2, vec![3], 0.9, 1e-10).expect("spec");
            let solver_a = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
            let solver_b = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
            let schedule_a = LearningRateSchedule::PowerLaw { coefficient: 1.0, exponent: 0.75 };
            let schedule_b = LearningRateSchedule::PowerLaw { coefficient: 1.0, exponent: 0.75 };
            let mut a = NashQLearner::with_zero_q(spec.clone(), solver_a, schedule_a).expect("a");
            let mut b = NashQLearner::with_zero_q(spec.clone(), solver_b, schedule_b).expect("b");

            for (t, r) in rewards.iter().copied().enumerate() {
                let sample = TransitionSample {
                    state: t % spec.num_states,
                    joint_action: vec![t % spec.action_counts[0]],
                    rewards: vec![r],
                    next_state: (t + 1) % spec.num_states,
                };
                let _ = a.update(&sample).expect("a update");
                let _ = b.update(&sample).expect("b update");
            }

            prop_assert_eq!(a.q(), b.q());
        }
    }
}
