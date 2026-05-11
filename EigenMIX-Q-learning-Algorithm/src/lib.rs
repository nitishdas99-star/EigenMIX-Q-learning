//! EigenMIX Q-learning crate skeleton.

pub mod core;
pub mod eigen;
pub mod eigenmix_update;
pub mod linalg;
pub mod mdp;
pub mod regularizer;
pub mod tmix;
pub mod trainer;

pub use crate::core::{
    ActionMask, EigenCovariance, EigenMixConfig, EigenMixError, ModelDims, Result, TmixParams,
    TrainingReport, validate_config, validate_finite_matrix, validate_q_and_mask,
};
pub use crate::mdp::{
    RewardModel, greedy_action, greedy_policy, standard_q_update_at, standard_q_update_scalar,
};
pub use crate::trainer::{
    TransitionModel, eigen_volume_delta, initialize_tmix_params, q_delta_squared,
    train_eigenmix_qlearning,
};
