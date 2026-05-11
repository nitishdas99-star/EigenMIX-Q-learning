use ndarray::{Array1, Array2};
use thiserror::Error;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub type Float = f64;
pub const DEFAULT_POLICY_SUM_TOLERANCE: Float = 1e-9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PolicyLossMode {
    PaperLiteralScore,
    MinimizeNegativeScore,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TpnConfig {
    pub gamma: Float,
    pub policy_sum_tolerance: Float,
    pub finite_check: bool,
    pub policy_loss_mode: PolicyLossMode,
}

impl Default for TpnConfig {
    fn default() -> Self {
        Self {
            gamma: 0.99,
            policy_sum_tolerance: DEFAULT_POLICY_SUM_TOLERANCE,
            finite_check: true,
            policy_loss_mode: PolicyLossMode::MinimizeNegativeScore,
        }
    }
}

pub fn default_config() -> TpnConfig {
    TpnConfig::default()
}

pub fn bootstrap_mask(done: bool) -> Float {
    if done { 0.0 } else { 1.0 }
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Transition {
    pub state: Array1<Float>,
    pub action: usize,
    pub reward: Float,
    pub next_state: Array1<Float>,
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TransitionBatch {
    pub states: Array2<Float>,
    pub actions: Vec<usize>,
    pub rewards: Array1<Float>,
    pub next_states: Array2<Float>,
    pub dones: Vec<bool>,
}

impl TransitionBatch {
    pub fn batch_size(&self) -> usize {
        self.states.nrows()
    }

    pub fn state_dim(&self) -> usize {
        self.states.ncols()
    }
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PredictionBatch {
    pub v_current: Array1<Float>,
    pub v_next: Array1<Float>,
    pub q_current_all: Array2<Float>,
    pub q_next_all: Array2<Float>,
    pub pi_current_all: Array2<Float>,
    pub pi_next_all: Array2<Float>,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TargetBatch {
    pub target_q: Array1<Float>,
    pub target_v1: Array1<Float>,
    pub target_v2: Array1<Float>,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct LossBatch {
    pub loss_q: Float,
    pub loss_v1: Float,
    pub loss_v2: Float,
    pub loss_v: Float,
    pub loss_p: Float,
    pub loss_total: Float,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TpnStepOutput {
    pub expected_q_current: Array1<Float>,
    pub expected_q_next: Array1<Float>,
    pub selected_q_current: Array1<Float>,
    pub targets: TargetBatch,
    pub losses: LossBatch,
}

#[derive(Debug, Clone, PartialEq, Error)]
pub enum TpnError {
    #[error("empty batch in `{field}`")]
    EmptyBatch { field: &'static str },
    #[error("empty action space in `{field}`")]
    EmptyActionSpace { field: &'static str },
    #[error("invalid gamma {gamma}; expected finite value in [0,1]")]
    InvalidGamma { gamma: Float },
    #[error("invalid tolerance {tolerance}; expected finite value > 0")]
    InvalidTolerance { tolerance: Float },
    #[error("non-finite value in `{field}` at flat index {index}")]
    NonFiniteValue { field: &'static str, index: usize },
    #[error("dimension mismatch for `{field}`: expected {expected:?}, found {found:?}")]
    DimensionMismatch {
        field: &'static str,
        expected: Vec<usize>,
        found: Vec<usize>,
    },
    #[error("invalid action index at sample {index}: action={action}, action_count={action_count}")]
    InvalidActionIndex {
        index: usize,
        action: usize,
        action_count: usize,
    },
    #[error("invalid policy probability at row {row}, action {action}: {value}")]
    InvalidPolicyProbability {
        row: usize,
        action: usize,
        value: Float,
    },
    #[error("invalid policy row sum at row {row}: sum={sum}, tolerance={tolerance}")]
    InvalidPolicyRowSum {
        row: usize,
        sum: Float,
        tolerance: Float,
    },
    #[error("invalid batch size for `{field}`: {size}; expected >= 1")]
    InvalidBatchSize { field: &'static str, size: usize },
    #[error("invalid sample size: requested {requested}; expected >= 1")]
    InvalidSampleSize { requested: usize },
    #[error("replay buffer is empty")]
    ReplayBufferEmpty,
    #[error("batch size mismatch for `{field}`: expected {expected}, found {found}")]
    BatchSizeMismatch {
        field: &'static str,
        expected: usize,
        found: usize,
    },
    #[error(
        "shape mismatch for `{field}`: expected [{expected_rows},{expected_cols}], found [{found_rows},{found_cols}]"
    )]
    ShapeMismatch2D {
        field: &'static str,
        expected_rows: usize,
        expected_cols: usize,
        found_rows: usize,
        found_cols: usize,
    },
    #[error("invalid policy sum tolerance {tolerance}; expected finite value > 0")]
    InvalidPolicySumTolerance { tolerance: Float },
    #[error("negative policy probability at row {row}, action {action}: {value}")]
    NegativePolicyProbability {
        row: usize,
        action: usize,
        value: Float,
    },
    #[error("replay buffer capacity must be >= 1, found {capacity}")]
    InvalidCapacity { capacity: usize },
    #[error("replay buffer has insufficient samples: requested {requested}, available {available}")]
    InsufficientReplayBuffer { requested: usize, available: usize },
    #[error("state dimension mismatch: expected {expected}, found {found}")]
    StateDimensionMismatch { expected: usize, found: usize },
}

fn dimension_mismatch(
    field: &'static str,
    expected: impl Into<Vec<usize>>,
    found: impl Into<Vec<usize>>,
) -> TpnError {
    TpnError::DimensionMismatch {
        field,
        expected: expected.into(),
        found: found.into(),
    }
}

pub fn validate_config(config: &TpnConfig) -> Result<(), TpnError> {
    if !config.gamma.is_finite() || !(0.0..=1.0).contains(&config.gamma) {
        return Err(TpnError::InvalidGamma {
            gamma: config.gamma,
        });
    }

    if !config.policy_sum_tolerance.is_finite() || config.policy_sum_tolerance <= 0.0 {
        return Err(TpnError::InvalidTolerance {
            tolerance: config.policy_sum_tolerance,
        });
    }

    Ok(())
}

pub fn validate_transition_batch(batch: &TransitionBatch) -> Result<(usize, usize), TpnError> {
    let b = batch.states.nrows();
    let d = batch.states.ncols();

    if b == 0 {
        return Err(TpnError::EmptyBatch { field: "states" });
    }
    if d == 0 {
        return Err(dimension_mismatch("states", [b, 1], [b, 0]));
    }
    if batch.actions.len() != b {
        return Err(dimension_mismatch("actions", [b], [batch.actions.len()]));
    }
    if batch.rewards.len() != b {
        return Err(dimension_mismatch("rewards", [b], [batch.rewards.len()]));
    }
    if batch.next_states.nrows() != b || batch.next_states.ncols() != d {
        return Err(dimension_mismatch(
            "next_states",
            [b, d],
            [batch.next_states.nrows(), batch.next_states.ncols()],
        ));
    }
    if batch.dones.len() != b {
        return Err(dimension_mismatch("dones", [b], [batch.dones.len()]));
    }

    Ok((b, d))
}

pub fn validate_prediction_batch(
    transitions: &TransitionBatch,
    predictions: &PredictionBatch,
) -> Result<(usize, usize, usize), TpnError> {
    let (b, d) = validate_transition_batch(transitions)?;

    if predictions.v_current.len() != b {
        return Err(dimension_mismatch(
            "v_current",
            [b],
            [predictions.v_current.len()],
        ));
    }
    if predictions.v_next.len() != b {
        return Err(dimension_mismatch(
            "v_next",
            [b],
            [predictions.v_next.len()],
        ));
    }

    if predictions.q_current_all.nrows() != b {
        return Err(dimension_mismatch(
            "q_current_all",
            [b, predictions.q_current_all.ncols()],
            [
                predictions.q_current_all.nrows(),
                predictions.q_current_all.ncols(),
            ],
        ));
    }

    let a = predictions.q_current_all.ncols();
    if a == 0 {
        return Err(TpnError::EmptyActionSpace {
            field: "q_current_all",
        });
    }

    if predictions.q_next_all.nrows() != b || predictions.q_next_all.ncols() != a {
        return Err(dimension_mismatch(
            "q_next_all",
            [b, a],
            [
                predictions.q_next_all.nrows(),
                predictions.q_next_all.ncols(),
            ],
        ));
    }

    if predictions.pi_current_all.nrows() != b || predictions.pi_current_all.ncols() != a {
        return Err(dimension_mismatch(
            "pi_current_all",
            [b, a],
            [
                predictions.pi_current_all.nrows(),
                predictions.pi_current_all.ncols(),
            ],
        ));
    }

    if predictions.pi_next_all.nrows() != b || predictions.pi_next_all.ncols() != a {
        return Err(dimension_mismatch(
            "pi_next_all",
            [b, a],
            [
                predictions.pi_next_all.nrows(),
                predictions.pi_next_all.ncols(),
            ],
        ));
    }

    Ok((b, d, a))
}

pub fn validate_policy_rows(policy: &Array2<Float>, tolerance: Float) -> Result<(), TpnError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(TpnError::InvalidTolerance { tolerance });
    }

    let b = policy.nrows();
    let a = policy.ncols();
    if b == 0 {
        return Err(TpnError::EmptyBatch { field: "policy" });
    }
    if a == 0 {
        return Err(TpnError::EmptyActionSpace { field: "policy" });
    }

    for (row_idx, row) in policy.rows().into_iter().enumerate() {
        let mut sum = 0.0;
        for (action_idx, value) in row.iter().copied().enumerate() {
            if !value.is_finite() {
                return Err(TpnError::NonFiniteValue {
                    field: "policy",
                    index: row_idx * a + action_idx,
                });
            }
            if value < 0.0 {
                return Err(TpnError::InvalidPolicyProbability {
                    row: row_idx,
                    action: action_idx,
                    value,
                });
            }
            sum += value;
        }

        if (sum - 1.0).abs() > tolerance {
            return Err(TpnError::InvalidPolicyRowSum {
                row: row_idx,
                sum,
                tolerance,
            });
        }
    }

    Ok(())
}

pub fn validate_actions(actions: &[usize], action_count: usize) -> Result<(), TpnError> {
    if action_count == 0 {
        return Err(TpnError::EmptyActionSpace { field: "actions" });
    }

    for (index, &action) in actions.iter().enumerate() {
        if action >= action_count {
            return Err(TpnError::InvalidActionIndex {
                index,
                action,
                action_count,
            });
        }
    }

    Ok(())
}

pub fn validate_action_indices(actions: &[usize], action_count: usize) -> Result<(), TpnError> {
    validate_actions(actions, action_count)
}

pub fn validate_finite_array1(values: &Array1<Float>, field: &'static str) -> Result<(), TpnError> {
    for (index, value) in values.iter().copied().enumerate() {
        if !value.is_finite() {
            return Err(TpnError::NonFiniteValue { field, index });
        }
    }

    Ok(())
}

pub fn validate_finite_array2(values: &Array2<Float>, field: &'static str) -> Result<(), TpnError> {
    let cols = values.ncols();
    for ((row, col), value) in values.indexed_iter() {
        if !value.is_finite() {
            return Err(TpnError::NonFiniteValue {
                field,
                index: row * cols + col,
            });
        }
    }

    Ok(())
}

pub fn validate_inputs(
    config: &TpnConfig,
    batch: &TransitionBatch,
    predictions: &PredictionBatch,
) -> Result<(), TpnError> {
    validate_config(config)?;
    let (_, _, action_count) = validate_prediction_batch(batch, predictions)?;

    validate_actions(&batch.actions, action_count)?;
    validate_policy_rows(&predictions.pi_current_all, config.policy_sum_tolerance)?;
    validate_policy_rows(&predictions.pi_next_all, config.policy_sum_tolerance)?;

    if config.finite_check {
        validate_finite_array2(&batch.states, "states")?;
        validate_finite_array1(&batch.rewards, "rewards")?;
        validate_finite_array2(&batch.next_states, "next_states")?;

        validate_finite_array1(&predictions.v_current, "v_current")?;
        validate_finite_array1(&predictions.v_next, "v_next")?;
        validate_finite_array2(&predictions.q_current_all, "q_current_all")?;
        validate_finite_array2(&predictions.q_next_all, "q_next_all")?;
        validate_finite_array2(&predictions.pi_current_all, "pi_current_all")?;
        validate_finite_array2(&predictions.pi_next_all, "pi_next_all")?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use ndarray::array;
    use proptest::prelude::*;

    fn minimal_transitions() -> TransitionBatch {
        TransitionBatch {
            states: array![[0.0]],
            actions: vec![0],
            rewards: array![1.0],
            next_states: array![[0.5]],
            dones: vec![false],
        }
    }

    fn minimal_predictions() -> PredictionBatch {
        PredictionBatch {
            v_current: array![0.1],
            v_next: array![0.2],
            q_current_all: array![[0.3]],
            q_next_all: array![[0.4]],
            pi_current_all: array![[1.0]],
            pi_next_all: array![[1.0]],
        }
    }

    #[test]
    fn valid_default_config_passes() {
        assert!(validate_config(&default_config()).is_ok());
    }

    #[test]
    fn bootstrap_mask_is_hand_checkable() {
        assert_abs_diff_eq!(bootstrap_mask(true), 0.0);
        assert_abs_diff_eq!(bootstrap_mask(false), 1.0);
    }

    #[test]
    fn minimum_shape_transition_batch_passes() {
        let (b, d) =
            validate_transition_batch(&minimal_transitions()).expect("B=1,D=1 should pass");
        assert_eq!((b, d), (1, 1));
    }

    #[test]
    fn gamma_boundary_zero_and_one_pass() {
        let c0 = TpnConfig {
            gamma: 0.0,
            ..default_config()
        };
        let c1 = TpnConfig {
            gamma: 1.0,
            ..default_config()
        };

        assert!(validate_config(&c0).is_ok());
        assert!(validate_config(&c1).is_ok());
    }

    #[test]
    fn invalid_gamma_returns_error() {
        let c = TpnConfig {
            gamma: -0.01,
            ..default_config()
        };
        let err = validate_config(&c).expect_err("invalid gamma must fail");
        assert!(matches!(err, TpnError::InvalidGamma { .. }));
    }

    #[test]
    fn dimension_mismatch_transition_batch_errors() {
        let mut batch = minimal_transitions();
        batch.actions = vec![0, 0];

        let err = validate_transition_batch(&batch).expect_err("dimension mismatch should fail");
        assert!(matches!(err, TpnError::DimensionMismatch { .. }));
    }

    #[test]
    fn non_finite_state_value_errors() {
        let mut batch = minimal_transitions();
        batch.states[[0, 0]] = Float::NAN;

        let config = default_config();
        let err = validate_inputs(&config, &batch, &minimal_predictions())
            .expect_err("non-finite state should fail");

        assert!(matches!(
            err,
            TpnError::NonFiniteValue {
                field: "states",
                ..
            }
        ));
    }

    #[test]
    fn policy_row_tolerance_correctness() {
        let tol = 1e-9;
        let valid = array![[0.5, 0.5 + tol * 0.5]];
        assert!(validate_policy_rows(&valid, tol).is_ok());

        let invalid = array![[0.5, 0.5 + tol * 2.0]];
        let err =
            validate_policy_rows(&invalid, tol).expect_err("policy sum beyond tolerance must fail");
        assert!(matches!(err, TpnError::InvalidPolicyRowSum { .. }));
    }

    proptest! {
        #[test]
        fn prop_valid_gamma_in_range_passes(gamma in 0.0f64..=1.0f64) {
            let cfg = TpnConfig { gamma, ..default_config() };
            prop_assert!(validate_config(&cfg).is_ok());
        }

        #[test]
        fn prop_bootstrap_mask_is_binary(done in any::<bool>()) {
            let m = bootstrap_mask(done);
            prop_assert!(m == 0.0 || m == 1.0);
        }

        #[test]
        fn prop_valid_policy_rows_pass_invalid_row_sum_fails(p in 0.0f64..=1.0f64) {
            let tol = 1e-9;
            let valid = array![[p, 1.0 - p]];
            prop_assert!(validate_policy_rows(&valid, tol).is_ok());

            let invalid = array![[p, 1.0 - p + 10.0 * tol]];
            prop_assert!(
                matches!(
                    validate_policy_rows(&invalid, tol),
                    Err(TpnError::InvalidPolicyRowSum { .. })
                ),
                "invalid row sum should fail"
            );
        }

        #[test]
        fn prop_valid_actions_pass_invalid_actions_fail(
            action_count in 1usize..32,
            actions in proptest::collection::vec(0usize..32, 1..32),
        ) {
            let valid: Vec<usize> = actions.iter().map(|a| a % action_count).collect();
            prop_assert!(validate_actions(&valid, action_count).is_ok());

            let mut invalid = valid.clone();
            invalid[0] = action_count;
            prop_assert!(
                matches!(
                    validate_actions(&invalid, action_count),
                    Err(TpnError::InvalidActionIndex { .. })
                ),
                "out-of-range action should fail"
            );
        }
    }
}
