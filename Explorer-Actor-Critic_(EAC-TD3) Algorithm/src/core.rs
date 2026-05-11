use thiserror::Error;

pub type Scalar = f64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchShape {
    pub batch: usize,
    pub state_dim: usize,
    pub action_dim: usize,
}

impl BatchShape {
    pub fn validate(&self) -> Result<(), EacError> {
        validate_batch_shape(self)
    }

    pub fn state_len(&self) -> Result<usize, EacError> {
        checked_flat_len(self.batch, self.state_dim)
    }

    pub fn action_len(&self) -> Result<usize, EacError> {
        checked_flat_len(self.batch, self.action_dim)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TransitionBatch {
    pub states: Vec<Scalar>,
    pub actions: Vec<Scalar>,
    pub rewards: Vec<Scalar>,
    pub next_states: Vec<Scalar>,
    pub masks: Vec<Scalar>,
    pub shape: BatchShape,
}

impl TransitionBatch {
    pub fn validate(&self) -> Result<(), EacError> {
        validate_transition_batch(self)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActionBatch {
    pub values: Vec<Scalar>,
    pub batch: usize,
    pub action_dim: usize,
}

impl ActionBatch {
    pub fn validate(&self) -> Result<(), EacError> {
        validate_action_batch(self)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct QPairBatch {
    pub q1: Vec<Scalar>,
    pub q2: Vec<Scalar>,
}

impl QPairBatch {
    pub fn validate(&self, batch: usize) -> Result<(), EacError> {
        validate_q_pair_batch(self, batch)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjectiveValue {
    pub score: Scalar,
    pub loss_for_minimizer: Scalar,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DiscountConfig {
    pub gamma: Scalar,
}

impl DiscountConfig {
    pub fn validate(&self) -> Result<(), EacError> {
        validate_discount(self.gamma)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoftUpdateConfig {
    pub tau: Scalar,
}

impl SoftUpdateConfig {
    pub fn validate(&self) -> Result<(), EacError> {
        validate_tau(self.tau)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjectiveConfig {
    pub beta: Scalar,
}

impl ObjectiveConfig {
    pub fn validate(&self) -> Result<(), EacError> {
        validate_nonnegative("beta", self.beta)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EntropyConfig {
    pub alpha: Scalar,
}

impl EntropyConfig {
    pub fn validate(&self) -> Result<(), EacError> {
        validate_nonnegative("alpha", self.alpha)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActionMixingConfig {
    pub explorer_probability: Scalar,
}

impl ActionMixingConfig {
    pub fn validate(&self) -> Result<(), EacError> {
        validate_probability("explorer_probability", self.explorer_probability)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Td3NoiseConfig {
    pub interaction_sigma: Scalar,
    pub target_sigma: Scalar,
    pub target_clip: Scalar,
}

impl Td3NoiseConfig {
    pub fn validate(&self) -> Result<(), EacError> {
        validate_noise_scale(self.interaction_sigma)?;
        validate_noise_scale(self.target_sigma)?;
        validate_clip(self.target_clip)
    }
}

pub trait DeterministicPolicy {
    fn actions(
        &self,
        states: &[Scalar],
        batch: usize,
        state_dim: usize,
    ) -> Result<ActionBatch, EacError>;
}

pub trait StochasticPolicy {
    fn sample_actions_and_logp(
        &self,
        states: &[Scalar],
        batch: usize,
        state_dim: usize,
    ) -> Result<(ActionBatch, Vec<Scalar>), EacError>;
}

pub trait TwinCritic {
    fn q_values(
        &self,
        states: &[Scalar],
        actions: &ActionBatch,
        batch: usize,
        state_dim: usize,
    ) -> Result<QPairBatch, EacError>;
}

#[derive(Debug, Error, Clone, PartialEq)]
pub enum EacError {
    #[error("batch must be non-empty")]
    EmptyBatch,

    #[error("batch dimensions must be positive")]
    InvalidDimension,

    #[error("length mismatch for {name}: expected {expected}, actual {actual}")]
    LengthMismatch {
        name: &'static str,
        expected: usize,
        actual: usize,
    },

    #[error("non-finite value in {name} at index {index}")]
    NonFiniteValue { name: &'static str, index: usize },

    #[error("invalid probability for {name}: {value}")]
    InvalidProbability { name: &'static str, value: Scalar },

    #[error("invalid discount gamma: {value}")]
    InvalidDiscount { value: Scalar },

    #[error("invalid tau: {value}")]
    InvalidTau { value: Scalar },

    #[error("invalid nonnegative scalar {name}: {value}")]
    InvalidNonnegative { name: &'static str, value: Scalar },

    #[error("invalid noise scale: {value}")]
    InvalidNoiseScale { value: Scalar },

    #[error("invalid clip value: {value}")]
    InvalidClip { value: Scalar },

    #[error("invalid action bounds")]
    InvalidActionBounds,

    #[error("backend error: {0}")]
    Backend(String),
}

pub fn validate_batch_shape(shape: &BatchShape) -> Result<(), EacError> {
    if shape.batch == 0 {
        return Err(EacError::EmptyBatch);
    }
    if shape.state_dim == 0 || shape.action_dim == 0 {
        return Err(EacError::InvalidDimension);
    }

    let _ = shape.state_len()?;
    let _ = shape.action_len()?;
    Ok(())
}

pub fn validate_transition_batch(batch: &TransitionBatch) -> Result<(), EacError> {
    validate_batch_shape(&batch.shape)?;

    let expected_state_len = batch.shape.state_len()?;
    if batch.states.len() != expected_state_len {
        return Err(EacError::LengthMismatch {
            name: "states",
            expected: expected_state_len,
            actual: batch.states.len(),
        });
    }

    if batch.next_states.len() != expected_state_len {
        return Err(EacError::LengthMismatch {
            name: "next_states",
            expected: expected_state_len,
            actual: batch.next_states.len(),
        });
    }

    let expected_action_len = batch.shape.action_len()?;
    if batch.actions.len() != expected_action_len {
        return Err(EacError::LengthMismatch {
            name: "actions",
            expected: expected_action_len,
            actual: batch.actions.len(),
        });
    }

    if batch.rewards.len() != batch.shape.batch {
        return Err(EacError::LengthMismatch {
            name: "rewards",
            expected: batch.shape.batch,
            actual: batch.rewards.len(),
        });
    }

    if batch.masks.len() != batch.shape.batch {
        return Err(EacError::LengthMismatch {
            name: "masks",
            expected: batch.shape.batch,
            actual: batch.masks.len(),
        });
    }

    validate_finite_slice("states", &batch.states)?;
    validate_finite_slice("actions", &batch.actions)?;
    validate_finite_slice("rewards", &batch.rewards)?;
    validate_finite_slice("next_states", &batch.next_states)?;
    validate_finite_slice("masks", &batch.masks)?;

    for &mask in &batch.masks {
        validate_probability("masks", mask)?;
    }

    Ok(())
}

pub fn validate_action_batch(batch: &ActionBatch) -> Result<(), EacError> {
    if batch.batch == 0 {
        return Err(EacError::EmptyBatch);
    }
    if batch.action_dim == 0 {
        return Err(EacError::InvalidDimension);
    }

    let expected = checked_flat_len(batch.batch, batch.action_dim)?;
    if batch.values.len() != expected {
        return Err(EacError::LengthMismatch {
            name: "action_values",
            expected,
            actual: batch.values.len(),
        });
    }

    validate_finite_slice("action_values", &batch.values)
}

pub fn validate_q_pair_batch(batch: &QPairBatch, expected_batch: usize) -> Result<(), EacError> {
    if expected_batch == 0 {
        return Err(EacError::EmptyBatch);
    }

    if batch.q1.len() != expected_batch {
        return Err(EacError::LengthMismatch {
            name: "q1",
            expected: expected_batch,
            actual: batch.q1.len(),
        });
    }

    if batch.q2.len() != expected_batch {
        return Err(EacError::LengthMismatch {
            name: "q2",
            expected: expected_batch,
            actual: batch.q2.len(),
        });
    }

    validate_finite_slice("q1", &batch.q1)?;
    validate_finite_slice("q2", &batch.q2)?;
    Ok(())
}

pub fn validate_finite_slice(name: &'static str, values: &[Scalar]) -> Result<(), EacError> {
    for (index, value) in values.iter().enumerate() {
        if !value.is_finite() {
            return Err(EacError::NonFiniteValue { name, index });
        }
    }
    Ok(())
}

pub fn validate_probability(name: &'static str, value: Scalar) -> Result<(), EacError> {
    if !value.is_finite() || !(0.0..=1.0).contains(&value) {
        return Err(EacError::InvalidProbability { name, value });
    }
    Ok(())
}

pub fn validate_discount(value: Scalar) -> Result<(), EacError> {
    if !value.is_finite() || !(0.0..=1.0).contains(&value) {
        return Err(EacError::InvalidDiscount { value });
    }
    Ok(())
}

pub fn validate_tau(value: Scalar) -> Result<(), EacError> {
    if !value.is_finite() || !(0.0..=1.0).contains(&value) {
        return Err(EacError::InvalidTau { value });
    }
    Ok(())
}

pub fn validate_nonnegative(name: &'static str, value: Scalar) -> Result<(), EacError> {
    if !value.is_finite() || value < 0.0 {
        return Err(EacError::InvalidNonnegative { name, value });
    }
    Ok(())
}

pub fn validate_noise_scale(value: Scalar) -> Result<(), EacError> {
    if !value.is_finite() || value < 0.0 {
        return Err(EacError::InvalidNoiseScale { value });
    }
    Ok(())
}

pub fn validate_clip(value: Scalar) -> Result<(), EacError> {
    if !value.is_finite() || value < 0.0 {
        return Err(EacError::InvalidClip { value });
    }
    Ok(())
}

fn checked_flat_len(batch: usize, dim: usize) -> Result<usize, EacError> {
    batch.checked_mul(dim).ok_or(EacError::InvalidDimension)
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;

    fn valid_transition_batch() -> TransitionBatch {
        TransitionBatch {
            states: vec![0.1, 0.2, 0.3, 0.4],
            actions: vec![0.5, 0.6],
            rewards: vec![1.0, -1.0],
            next_states: vec![0.11, 0.22, 0.33, 0.44],
            masks: vec![1.0, 0.0],
            shape: BatchShape {
                batch: 2,
                state_dim: 2,
                action_dim: 1,
            },
        }
    }

    #[test]
    fn valid_transition_batch_passes() {
        let batch = valid_transition_batch();
        assert!(validate_transition_batch(&batch).is_ok());
    }

    #[test]
    fn empty_batch_rejected() {
        let mut batch = valid_transition_batch();
        batch.shape.batch = 0;
        let result = validate_transition_batch(&batch);
        assert_eq!(result, Err(EacError::EmptyBatch));
    }

    #[test]
    fn zero_state_dim_rejected() {
        let mut batch = valid_transition_batch();
        batch.shape.state_dim = 0;
        let result = validate_transition_batch(&batch);
        assert_eq!(result, Err(EacError::InvalidDimension));
    }

    #[test]
    fn state_length_mismatch_rejected() {
        let mut batch = valid_transition_batch();
        let _ = batch.states.pop();
        let result = validate_transition_batch(&batch);
        assert_eq!(
            result,
            Err(EacError::LengthMismatch {
                name: "states",
                expected: 4,
                actual: 3,
            })
        );
    }

    #[test]
    fn action_length_mismatch_rejected() {
        let mut batch = valid_transition_batch();
        batch.actions.clear();
        let result = validate_transition_batch(&batch);
        assert_eq!(
            result,
            Err(EacError::LengthMismatch {
                name: "actions",
                expected: 2,
                actual: 0,
            })
        );
    }

    #[test]
    fn nan_reward_rejected() {
        let mut batch = valid_transition_batch();
        batch.rewards[0] = Scalar::NAN;
        let result = validate_transition_batch(&batch);
        assert_eq!(
            result,
            Err(EacError::NonFiniteValue {
                name: "rewards",
                index: 0,
            })
        );
    }

    #[test]
    fn discount_boundary_values_pass() {
        assert!(validate_discount(0.0).is_ok());
        assert!(validate_discount(1.0).is_ok());
    }

    #[test]
    fn probability_outside_range_rejected() {
        let result = validate_probability("p", 1.001);
        assert_eq!(
            result,
            Err(EacError::InvalidProbability {
                name: "p",
                value: 1.001,
            })
        );
    }

    #[test]
    fn tolerance_not_needed_for_exact_validation() {
        assert_abs_diff_eq!(1.0, 0.5 + 0.5, epsilon = 1e-12);
        assert!(validate_tau(1.0).is_ok());
    }
}

#[cfg(all(test, feature = "proptest"))]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn generated_valid_shapes_always_produce_expected_flat_lengths(
            batch in 1usize..256,
            state_dim in 1usize..64,
            action_dim in 1usize..64,
        ) {
            let shape = BatchShape { batch, state_dim, action_dim };
            let state_len = shape.state_len().unwrap();
            let action_len = shape.action_len().unwrap();
            prop_assert_eq!(state_len, batch * state_dim);
            prop_assert_eq!(action_len, batch * action_dim);
        }

        #[test]
        fn any_generated_gamma_in_range_passes(gamma in 0.0f64..=1.0f64) {
            prop_assert!(validate_discount(gamma).is_ok());
        }

        #[test]
        fn any_generated_probability_in_range_passes(p in 0.0f64..=1.0f64) {
            prop_assert!(validate_probability("p", p).is_ok());
        }

        #[test]
        fn any_injected_nan_or_infinity_fails_finite_validation(
            index in 0usize..10,
            inf_sign in prop_oneof![Just(Scalar::INFINITY), Just(Scalar::NEG_INFINITY), Just(Scalar::NAN)],
        ) {
            let mut values = vec![0.0; 10];
            values[index] = inf_sign;
            let result = validate_finite_slice("values", &values);
            match result {
                Err(EacError::NonFiniteValue { name, index: i }) => {
                    prop_assert_eq!(name, "values");
                    prop_assert_eq!(i, index);
                }
                _ => prop_assert!(false),
            }
        }
    }
}
