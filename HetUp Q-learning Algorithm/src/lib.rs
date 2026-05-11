//! Tabular HetUp Q-learning crate.

pub mod action_policy;
pub mod core_types;
pub mod gap_metrics;
pub mod hetup_tabular;
pub mod q_table;
pub mod runner;
pub mod targets;

pub use action_policy::epsilon_greedy_action;
pub use core_types::{
    validate_params, ActionClass, ActionId, ActionLayout, ActiveTable, HetUpError, LearningParams,
    OptimalActions, StateId, StepReport, TargetKind, Transition,
};
pub use hetup_tabular::{hetup_update, HetUpAgent};
pub use q_table::QTable;

/// Compute normalized gap for a single-run state estimate.
pub fn normalized_gap_for_state(
    q1: &QTable,
    q2: &QTable,
    state: StateId,
    optimal_actions: &OptimalActions,
) -> Result<f64, HetUpError> {
    gap_metrics::normalized_gap_for_state_single_run(q1, q2, state, optimal_actions)
}
