use thiserror::Error;

/// Player index alias.
pub type PlayerIndex = usize;
/// State index alias.
pub type StateIndex = usize;
/// Per-player action index alias.
pub type ActionIndex = usize;
/// Flat joint-action index alias.
pub type JointActionIndex = usize;

/// Default numerical tolerance used across validation routines.
pub const DEFAULT_TOLERANCE: f64 = 1e-10;

/// Core crate error type.
#[derive(Debug, Error, Clone, PartialEq)]
pub enum NashQError {
    #[error("invalid number of players")]
    InvalidNumPlayers,
    #[error("invalid number of states")]
    InvalidNumStates,
    #[error("invalid action count")]
    InvalidActionCount,
    #[error("invalid discount")]
    InvalidDiscount,
    #[error("invalid tolerance")]
    InvalidTolerance,
    #[error("invalid learning rate")]
    InvalidLearningRate,
    #[error("dimension mismatch")]
    DimensionMismatch,
    #[error("joint action out of bounds")]
    JointActionOutOfBounds,
    #[error("state out of bounds")]
    StateOutOfBounds,
    #[error("non-finite float encountered")]
    NonFiniteFloat,
    #[error("invalid probability value")]
    ProbabilityInvalid,
    #[error("probability does not sum to one")]
    ProbabilityDoesNotSumToOne,
    #[error("joint action count overflow")]
    JointActionCountOverflow,
    #[error("counter overflow")]
    CounterOverflow,
    #[error("no equilibrium found")]
    NoEquilibriumFound,
    #[error("unsupported equilibrium class")]
    UnsupportedEquilibriumClass,
}

/// Static game configuration.
#[derive(Clone, Debug, PartialEq)]
pub struct GameSpec {
    /// Number of players.
    pub num_players: usize,
    /// Number of states.
    pub num_states: usize,
    /// Action counts per player.
    pub action_counts: Vec<usize>,
    /// Discount factor in `[0, 1)`.
    pub discount: f64,
    /// Numeric tolerance, strictly positive.
    pub tolerance: f64,
}

impl GameSpec {
    /// Creates and validates a game specification.
    pub fn new(
        num_players: usize,
        num_states: usize,
        action_counts: Vec<usize>,
        discount: f64,
        tolerance: f64,
    ) -> Result<Self, NashQError> {
        if num_players == 0 {
            return Err(NashQError::InvalidNumPlayers);
        }
        if num_states == 0 {
            return Err(NashQError::InvalidNumStates);
        }
        if action_counts.len() != num_players {
            return Err(NashQError::DimensionMismatch);
        }
        if action_counts.contains(&0) {
            return Err(NashQError::InvalidActionCount);
        }
        validate_discount(discount)?;
        validate_tolerance(tolerance)?;
        checked_joint_action_count(&action_counts)?;

        Ok(Self {
            num_players,
            num_states,
            action_counts,
            discount,
            tolerance,
        })
    }

    /// Returns joint-action count `J = prod_k a_k`.
    #[must_use]
    pub fn joint_action_count(&self) -> usize {
        self.action_counts
            .iter()
            .fold(1_usize, |acc, &a_k| acc.saturating_mul(a_k))
    }

    /// Validates a state index.
    pub fn validate_state(&self, state: StateIndex) -> Result<(), NashQError> {
        if state < self.num_states {
            Ok(())
        } else {
            Err(NashQError::StateOutOfBounds)
        }
    }

    /// Validates a player index.
    pub fn validate_player(&self, player: PlayerIndex) -> Result<(), NashQError> {
        if player < self.num_players {
            Ok(())
        } else {
            Err(NashQError::DimensionMismatch)
        }
    }

    /// Validates a pure action for a specific player.
    pub fn validate_action(
        &self,
        player: PlayerIndex,
        action: ActionIndex,
    ) -> Result<(), NashQError> {
        self.validate_player(player)?;
        if action < self.action_counts[player] {
            Ok(())
        } else {
            Err(NashQError::JointActionOutOfBounds)
        }
    }

    /// Validates a joint action tuple against all action ranges.
    pub fn validate_joint_action(&self, joint_action: &[ActionIndex]) -> Result<(), NashQError> {
        if joint_action.len() != self.num_players {
            return Err(NashQError::DimensionMismatch);
        }
        for (k, &a_k) in joint_action.iter().enumerate() {
            self.validate_action(k, a_k)?;
        }
        Ok(())
    }
}

/// One sampled transition used by asynchronous updates.
#[derive(Clone, Debug, PartialEq)]
pub struct TransitionSample {
    /// Current state.
    pub state: StateIndex,
    /// Joint action tuple.
    pub joint_action: Vec<ActionIndex>,
    /// Reward vector for all players.
    pub rewards: Vec<f64>,
    /// Next state.
    pub next_state: StateIndex,
}

impl TransitionSample {
    /// Validates transition-sample dimensions and numeric fields.
    pub fn validate(&self, spec: &GameSpec) -> Result<(), NashQError> {
        spec.validate_state(self.state)?;
        spec.validate_state(self.next_state)?;
        spec.validate_joint_action(&self.joint_action)?;
        if self.rewards.len() != spec.num_players {
            return Err(NashQError::DimensionMismatch);
        }
        if self.rewards.iter().any(|x| !x.is_finite()) {
            return Err(NashQError::NonFiniteFloat);
        }
        Ok(())
    }
}

/// Validates `discount` in `[0, 1)`.
pub fn validate_discount(discount: f64) -> Result<(), NashQError> {
    if discount.is_finite() && (0.0..1.0).contains(&discount) {
        Ok(())
    } else {
        Err(NashQError::InvalidDiscount)
    }
}

/// Validates `tolerance > 0`.
pub fn validate_tolerance(tolerance: f64) -> Result<(), NashQError> {
    if tolerance.is_finite() && tolerance > 0.0 {
        Ok(())
    } else {
        Err(NashQError::InvalidTolerance)
    }
}

/// Validates `learning_rate` in `[0, 1]`.
pub fn validate_learning_rate(alpha: f64) -> Result<(), NashQError> {
    if alpha.is_finite() && (0.0..=1.0).contains(&alpha) {
        Ok(())
    } else {
        Err(NashQError::InvalidLearningRate)
    }
}

/// Checks joint-action product with overflow detection.
pub fn checked_joint_action_count(action_counts: &[usize]) -> Result<usize, NashQError> {
    let mut product = 1_usize;
    for &a_k in action_counts {
        product = product
            .checked_mul(a_k)
            .ok_or(NashQError::JointActionCountOverflow)?;
    }
    Ok(product)
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use proptest::prelude::*;

    #[test]
    fn game_spec_valid_two_player() {
        let spec = GameSpec::new(2, 3, vec![2, 4], 0.95, DEFAULT_TOLERANCE).expect("valid spec");
        assert_eq!(spec.num_players, 2);
        assert_eq!(spec.num_states, 3);
        assert_eq!(spec.joint_action_count(), 8);
    }

    #[test]
    fn game_spec_rejects_zero_states() {
        let err = GameSpec::new(2, 0, vec![2, 2], 0.9, DEFAULT_TOLERANCE).expect_err("invalid");
        assert_eq!(err, NashQError::InvalidNumStates);
    }

    #[test]
    fn game_spec_rejects_empty_players() {
        let err = GameSpec::new(0, 1, vec![], 0.9, DEFAULT_TOLERANCE).expect_err("invalid");
        assert_eq!(err, NashQError::InvalidNumPlayers);
    }

    #[test]
    fn game_spec_rejects_zero_action_count() {
        let err = GameSpec::new(2, 1, vec![2, 0], 0.9, DEFAULT_TOLERANCE).expect_err("invalid");
        assert_eq!(err, NashQError::InvalidActionCount);
    }

    #[test]
    fn discount_boundary_values() {
        assert!(validate_discount(0.0).is_ok());
        let almost_one = 1.0 - 1e-12;
        assert_abs_diff_eq!(almost_one, almost_one, epsilon = 1e-15);
        assert!(validate_discount(almost_one).is_ok());
        assert_eq!(validate_discount(1.0), Err(NashQError::InvalidDiscount));
    }

    #[test]
    fn joint_action_validation_dimension_mismatch() {
        let spec = GameSpec::new(2, 1, vec![2, 2], 0.9, DEFAULT_TOLERANCE).expect("valid");
        let err = spec
            .validate_joint_action(&[0])
            .expect_err("dimension mismatch expected");
        assert_eq!(err, NashQError::DimensionMismatch);
    }

    #[test]
    fn joint_action_validation_out_of_bounds() {
        let spec = GameSpec::new(2, 1, vec![2, 2], 0.9, DEFAULT_TOLERANCE).expect("valid");
        let err = spec
            .validate_joint_action(&[0, 2])
            .expect_err("out of bounds expected");
        assert_eq!(err, NashQError::JointActionOutOfBounds);
    }

    #[test]
    fn transition_sample_rejects_non_finite_reward() {
        let spec = GameSpec::new(2, 2, vec![2, 2], 0.9, DEFAULT_TOLERANCE).expect("valid");
        let sample = TransitionSample {
            state: 0,
            joint_action: vec![0, 0],
            rewards: vec![1.0, f64::NAN],
            next_state: 1,
        };
        let err = sample.validate(&spec).expect_err("invalid sample");
        assert_eq!(err, NashQError::NonFiniteFloat);
    }

    #[test]
    fn joint_action_count_overflow() {
        let err = checked_joint_action_count(&[usize::MAX, 2]).expect_err("overflow expected");
        assert_eq!(err, NashQError::JointActionCountOverflow);
    }

    proptest! {
        #[test]
        fn prop_valid_specs_preserve_product_dimensions(
            num_players in 1usize..5,
            num_states in 1usize..10,
        ) {
            let action_counts = vec![2usize; num_players];
            let spec = GameSpec::new(num_players, num_states, action_counts.clone(), 0.9, DEFAULT_TOLERANCE)
                .expect("valid generated spec");
            let expected = action_counts.iter().product::<usize>();
            prop_assert_eq!(spec.joint_action_count(), expected);
        }

        #[test]
        fn prop_valid_states_pass(
            num_states in 1usize..50,
            state in 0usize..50,
        ) {
            let spec = GameSpec::new(1, num_states, vec![2], 0.9, DEFAULT_TOLERANCE).expect("valid");
            if state < num_states {
                prop_assert!(spec.validate_state(state).is_ok());
            }
        }

        #[test]
        fn prop_invalid_states_fail(num_states in 1usize..20, extra in 0usize..20) {
            let spec = GameSpec::new(2, num_states, vec![2,2], 0.9, DEFAULT_TOLERANCE).expect("valid");
            let bad_state = num_states + extra;
            if bad_state >= num_states {
                prop_assert_eq!(spec.validate_state(bad_state), Err(NashQError::StateOutOfBounds));
            }
        }

        #[test]
        fn prop_valid_joint_actions_pass(a0 in 1usize..5, a1 in 1usize..5) {
            let spec = GameSpec::new(2, 2, vec![a0, a1], 0.9, DEFAULT_TOLERANCE).expect("valid");
            let ja = vec![a0 - 1, a1 - 1];
            prop_assert!(spec.validate_joint_action(&ja).is_ok());
        }

        #[test]
        fn prop_invalid_discounts_fail(d in -10.0f64..10.0f64) {
            let valid = d.is_finite() && (0.0..1.0).contains(&d);
            let got = validate_discount(d);
            if valid {
                prop_assert!(got.is_ok());
            } else {
                prop_assert_eq!(got, Err(NashQError::InvalidDiscount));
            }
        }
    }
}
