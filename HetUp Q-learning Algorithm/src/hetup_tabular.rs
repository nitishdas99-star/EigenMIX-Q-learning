use rand::Rng;

use crate::action_policy::{choose_active_table, classify_action};
use crate::core_types::{
    validate_params, validate_transition, ActionClass, ActionLayout, ActiveTable, HetUpError,
    LearningParams, OptimalActions, StateId, StepReport, TargetKind, Transition,
};
use crate::q_table::{ensure_compatible, QTable};
use crate::targets::{apply_scalar_update, compute_target};

/// Tabular HetUp agent holding two Q-tables and known optimal-action sets.
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[derive(Debug, Clone)]
pub struct HetUpAgent {
    pub q1: QTable,
    pub q2: QTable,
    pub params: LearningParams,
    pub optimal_actions: OptimalActions,
}

impl HetUpAgent {
    /// Create a new zero-initialized agent.
    pub fn new(
        layout: ActionLayout,
        params: LearningParams,
        optimal_actions: OptimalActions,
    ) -> Result<Self, HetUpError> {
        validate_params(&params)?;
        optimal_actions.validate(&layout)?;
        let q1 = QTable::zeros(layout.clone())?;
        let q2 = QTable::zeros(layout)?;
        Ok(Self {
            q1,
            q2,
            params,
            optimal_actions,
        })
    }

    /// Build an agent from pre-existing Q-tables.
    pub fn with_tables(
        q1: QTable,
        q2: QTable,
        params: LearningParams,
        optimal_actions: OptimalActions,
    ) -> Result<Self, HetUpError> {
        validate_params(&params)?;
        ensure_compatible(&q1, &q2)?;
        optimal_actions.validate(q1.layout())?;
        Ok(Self {
            q1,
            q2,
            params,
            optimal_actions,
        })
    }

    /// Apply one HetUp update step.
    pub fn update<R: Rng + ?Sized>(
        &mut self,
        transition: Transition,
        rng: &mut R,
    ) -> Result<StepReport, HetUpError> {
        hetup_update(
            &mut self.q1,
            &mut self.q2,
            transition,
            &self.optimal_actions,
            self.params,
            rng,
        )
    }

    /// Average Q-value for one `(state, action)` entry.
    pub fn q_average(
        &self,
        state: StateId,
        action: crate::core_types::ActionId,
    ) -> Result<f64, HetUpError> {
        QTable::average_value(&self.q1, &self.q2, state, action)
    }
}

/// One-step HetUp update over two Q-tables.
pub fn hetup_update<R: Rng + ?Sized>(
    q1: &mut QTable,
    q2: &mut QTable,
    transition: Transition,
    optimal_actions: &OptimalActions,
    params: LearningParams,
    rng: &mut R,
) -> Result<StepReport, HetUpError> {
    validate_params(&params)?;
    ensure_compatible(q1, q2)?;
    optimal_actions.validate(q1.layout())?;
    validate_transition(q1.layout(), &transition)?;

    let action_class = classify_action(
        optimal_actions,
        transition.state,
        transition.action,
        q1.layout(),
    )?;
    let active_table = choose_active_table(rng);
    let target_kind = match action_class {
        ActionClass::Optimal => TargetKind::Overestimate,
        ActionClass::Suboptimal => TargetKind::Underestimate,
    };

    let target = compute_target(target_kind, active_table, q1, q2, transition, params.gamma)?;
    let old_value = match active_table {
        ActiveTable::Table1 => q1.get(transition.state, transition.action)?,
        ActiveTable::Table2 => q2.get(transition.state, transition.action)?,
    };
    let new_value = apply_scalar_update(old_value, target, params.alpha)?;

    match active_table {
        ActiveTable::Table1 => q1.set(transition.state, transition.action, new_value)?,
        ActiveTable::Table2 => q2.set(transition.state, transition.action, new_value)?,
    }

    Ok(StepReport {
        active_table,
        action_class,
        target_kind,
        old_value,
        target,
        new_value,
    })
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    use super::*;

    fn layout_2x2() -> ActionLayout {
        ActionLayout {
            actions_per_state: vec![2, 2],
        }
    }

    fn params(alpha: f64, gamma: f64) -> LearningParams {
        LearningParams {
            alpha,
            gamma,
            epsilon: 0.1,
        }
    }

    fn optimal_actions() -> OptimalActions {
        OptimalActions {
            actions: vec![vec![0], vec![0]],
        }
    }

    #[test]
    fn optimal_action_uses_overestimate_target() {
        let mut q1 =
            QTable::from_values(layout_2x2(), vec![vec![1.0, 0.0], vec![2.0, 1.0]]).expect("q1");
        let mut q2 =
            QTable::from_values(layout_2x2(), vec![vec![1.0, 0.0], vec![2.0, 1.0]]).expect("q2");
        let mut rng = ChaCha8Rng::seed_from_u64(11);
        let report = hetup_update(
            &mut q1,
            &mut q2,
            Transition {
                state: 0,
                action: 0,
                reward: 1.0,
                next_state: 1,
                done: false,
            },
            &optimal_actions(),
            params(0.1, 0.9),
            &mut rng,
        )
        .expect("update");
        assert_eq!(report.action_class, ActionClass::Optimal);
        assert_eq!(report.target_kind, TargetKind::Overestimate);
    }

    #[test]
    fn suboptimal_action_uses_underestimate_target() {
        let mut q1 =
            QTable::from_values(layout_2x2(), vec![vec![1.0, 2.0], vec![2.0, 1.0]]).expect("q1");
        let mut q2 =
            QTable::from_values(layout_2x2(), vec![vec![1.0, 2.0], vec![2.0, 1.0]]).expect("q2");
        let mut rng = ChaCha8Rng::seed_from_u64(12);
        let report = hetup_update(
            &mut q1,
            &mut q2,
            Transition {
                state: 0,
                action: 1,
                reward: 1.0,
                next_state: 1,
                done: false,
            },
            &optimal_actions(),
            params(0.1, 0.9),
            &mut rng,
        )
        .expect("update");
        assert_eq!(report.action_class, ActionClass::Suboptimal);
        assert_eq!(report.target_kind, TargetKind::Underestimate);
    }

    #[test]
    fn hand_checkable_overestimate_update() {
        let mut q1 =
            QTable::from_values(layout_2x2(), vec![vec![1.0, 0.0], vec![2.0, 4.0]]).expect("q1");
        let mut q2 =
            QTable::from_values(layout_2x2(), vec![vec![1.0, 0.0], vec![2.0, 4.0]]).expect("q2");
        let mut rng = ChaCha8Rng::seed_from_u64(13);

        let report = hetup_update(
            &mut q1,
            &mut q2,
            Transition {
                state: 0,
                action: 0,
                reward: 2.0,
                next_state: 1,
                done: false,
            },
            &optimal_actions(),
            params(0.25, 0.5),
            &mut rng,
        )
        .expect("update");

        assert_eq!(report.target_kind, TargetKind::Overestimate);
        assert_abs_diff_eq!(report.old_value, 1.0, epsilon = 1e-12);
        assert_abs_diff_eq!(report.target, 4.0, epsilon = 1e-12);
        assert_abs_diff_eq!(report.new_value, 1.75, epsilon = 1e-12);

        match report.active_table {
            ActiveTable::Table1 => {
                assert_abs_diff_eq!(q1.get(0, 0).expect("q1 updated"), 1.75, epsilon = 1e-12);
                assert_abs_diff_eq!(q2.get(0, 0).expect("q2 unchanged"), 1.0, epsilon = 1e-12);
            }
            ActiveTable::Table2 => {
                assert_abs_diff_eq!(q2.get(0, 0).expect("q2 updated"), 1.75, epsilon = 1e-12);
                assert_abs_diff_eq!(q1.get(0, 0).expect("q1 unchanged"), 1.0, epsilon = 1e-12);
            }
        }
    }

    #[test]
    fn hand_checkable_underestimate_update() {
        let mut q1 =
            QTable::from_values(layout_2x2(), vec![vec![0.0, 2.0], vec![5.0, 1.0]]).expect("q1");
        let mut q2 =
            QTable::from_values(layout_2x2(), vec![vec![0.0, 2.0], vec![5.0, 1.0]]).expect("q2");
        let mut rng = ChaCha8Rng::seed_from_u64(14);

        let report = hetup_update(
            &mut q1,
            &mut q2,
            Transition {
                state: 0,
                action: 1,
                reward: 1.0,
                next_state: 1,
                done: false,
            },
            &optimal_actions(),
            params(0.5, 0.5),
            &mut rng,
        )
        .expect("update");

        assert_eq!(report.target_kind, TargetKind::Underestimate);
        assert_abs_diff_eq!(report.old_value, 2.0, epsilon = 1e-12);
        assert_abs_diff_eq!(report.target, 3.5, epsilon = 1e-12);
        assert_abs_diff_eq!(report.new_value, 2.75, epsilon = 1e-12);

        match report.active_table {
            ActiveTable::Table1 => {
                assert_abs_diff_eq!(q1.get(0, 1).expect("q1 updated"), 2.75, epsilon = 1e-12);
                assert_abs_diff_eq!(q2.get(0, 1).expect("q2 unchanged"), 2.0, epsilon = 1e-12);
            }
            ActiveTable::Table2 => {
                assert_abs_diff_eq!(q2.get(0, 1).expect("q2 updated"), 2.75, epsilon = 1e-12);
                assert_abs_diff_eq!(q1.get(0, 1).expect("q1 unchanged"), 2.0, epsilon = 1e-12);
            }
        }
    }

    #[test]
    fn terminal_update_no_bootstrap() {
        let mut agent =
            HetUpAgent::new(layout_2x2(), params(0.5, 0.9), optimal_actions()).expect("agent");
        let mut rng = ChaCha8Rng::seed_from_u64(10);
        let report = agent
            .update(
                Transition {
                    state: 0,
                    action: 0,
                    reward: 2.0,
                    next_state: 99,
                    done: true,
                },
                &mut rng,
            )
            .expect("update");
        assert_eq!(report.target, 2.0);
        assert_eq!(report.new_value, 1.0);
    }

    #[test]
    fn invalid_action_errors() {
        let mut q1 = QTable::zeros(layout_2x2()).expect("q1");
        let mut q2 = QTable::zeros(layout_2x2()).expect("q2");
        let mut rng = ChaCha8Rng::seed_from_u64(15);
        let err = hetup_update(
            &mut q1,
            &mut q2,
            Transition {
                state: 0,
                action: 99,
                reward: 0.0,
                next_state: 1,
                done: false,
            },
            &optimal_actions(),
            params(0.1, 0.9),
            &mut rng,
        )
        .expect_err("invalid action should error");
        assert_eq!(err, HetUpError::InvalidAction);
    }

    #[test]
    fn dimension_mismatch_errors() {
        let mut q1 = QTable::zeros(ActionLayout {
            actions_per_state: vec![2, 2],
        })
        .expect("q1");
        let mut q2 = QTable::zeros(ActionLayout {
            actions_per_state: vec![2, 3],
        })
        .expect("q2");
        let mut rng = ChaCha8Rng::seed_from_u64(16);
        let err = hetup_update(
            &mut q1,
            &mut q2,
            Transition {
                state: 0,
                action: 0,
                reward: 0.0,
                next_state: 1,
                done: false,
            },
            &optimal_actions(),
            params(0.1, 0.9),
            &mut rng,
        )
        .expect_err("dimension mismatch should error");
        assert_eq!(err, HetUpError::DimensionMismatch);
    }

    #[test]
    fn numeric_stability_extreme_reward() {
        let large = 1.0e308;
        let mut q1 = QTable::from_values(layout_2x2(), vec![vec![1.0e307, 0.0], vec![0.0, 0.0]])
            .expect("q1");
        let mut q2 = QTable::from_values(layout_2x2(), vec![vec![1.0e307, 0.0], vec![0.0, 0.0]])
            .expect("q2");
        let mut rng = ChaCha8Rng::seed_from_u64(17);
        let report = hetup_update(
            &mut q1,
            &mut q2,
            Transition {
                state: 0,
                action: 0,
                reward: large,
                next_state: 1,
                done: false,
            },
            &optimal_actions(),
            params(0.5, 0.0),
            &mut rng,
        )
        .expect("extreme reward update");
        assert!(report.target.is_finite());
        assert!(report.new_value.is_finite());
    }

    #[test]
    fn deterministic_seed_reproduces_active_tables() {
        let mut q1_a = QTable::zeros(layout_2x2()).expect("q1_a");
        let mut q2_a = QTable::zeros(layout_2x2()).expect("q2_a");
        let mut q1_b = QTable::zeros(layout_2x2()).expect("q1_b");
        let mut q2_b = QTable::zeros(layout_2x2()).expect("q2_b");
        let mut rng_a = ChaCha8Rng::seed_from_u64(20260504);
        let mut rng_b = ChaCha8Rng::seed_from_u64(20260504);
        let mut tables_a = Vec::new();
        let mut tables_b = Vec::new();

        for step in 0..64usize {
            let transition = Transition {
                state: 0,
                action: step % 2,
                reward: 1.0,
                next_state: 1,
                done: true,
            };
            let report_a = hetup_update(
                &mut q1_a,
                &mut q2_a,
                transition,
                &optimal_actions(),
                params(0.1, 0.9),
                &mut rng_a,
            )
            .expect("update a");
            let report_b = hetup_update(
                &mut q1_b,
                &mut q2_b,
                transition,
                &optimal_actions(),
                params(0.1, 0.9),
                &mut rng_b,
            )
            .expect("update b");
            tables_a.push(report_a.active_table);
            tables_b.push(report_b.active_table);
        }

        assert_eq!(tables_a, tables_b);
        assert_eq!(q1_a, q1_b);
        assert_eq!(q2_a, q2_b);
    }
}
