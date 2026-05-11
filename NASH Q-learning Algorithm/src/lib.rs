//! Dense tabular Nash Q-learning for finite discounted stochastic games.
//!
//! This crate provides a modular implementation of asynchronous Nash Q-learning
//! with pluggable equilibrium solvers and learning-rate schedules.

pub mod convergence;
pub mod core;
pub mod equilibrium;
pub mod learner;
pub mod operator;
pub mod schedule;
pub mod strategy;
pub mod table;

pub use convergence::{
    ComplexityReport, ContractionDiagnostic, ResidualReport, complexity_report,
    empirical_contraction_check, q_max_norm, sample_residual,
};
pub use core::{
    ActionIndex, DEFAULT_TOLERANCE, GameSpec, JointActionIndex, NashQError, PlayerIndex,
    StateIndex, TransitionSample,
};
pub use equilibrium::{
    EquilibriumKind, EquilibriumProfile, EquilibriumSolver, PureEquilibriumMode,
    PureEquilibriumScanner,
};
pub use learner::{NashQLearner, UpdateReport};
pub use operator::{
    NashTargets, apply_async_update, compute_targets, nashq_update, stage_expected_payoff,
};
pub use schedule::{LearningRateSchedule, VisitCounters};
pub use strategy::{MixedStrategy, StrategyProfile};
pub use table::{QTables, TableShape, decode_joint_action, encode_joint_action};
