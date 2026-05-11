use crate::core::{GameSpec, NashQError, PlayerIndex, StateIndex};
use crate::table::{QTables, decode_joint_action};

/// Mixed strategy over one player's action space.
#[derive(Clone, Debug, PartialEq)]
pub struct MixedStrategy {
    probs: Vec<f64>,
}

/// Joint strategy profile with one mixed strategy per player.
#[derive(Clone, Debug, PartialEq)]
pub struct StrategyProfile {
    strategies: Vec<MixedStrategy>,
}

impl MixedStrategy {
    /// Constructs a mixed strategy with simplex validation.
    pub fn new(probs: Vec<f64>, expected_len: usize, tolerance: f64) -> Result<Self, NashQError> {
        if probs.len() != expected_len {
            return Err(NashQError::DimensionMismatch);
        }
        validate_simplex(&probs, tolerance)?;
        Ok(Self { probs })
    }

    /// Constructs a one-hot pure strategy.
    pub fn pure(action_count: usize, action: usize) -> Result<Self, NashQError> {
        if action_count == 0 {
            return Err(NashQError::InvalidActionCount);
        }
        if action >= action_count {
            return Err(NashQError::JointActionOutOfBounds);
        }
        let mut probs = vec![0.0_f64; action_count];
        probs[action] = 1.0;
        Ok(Self { probs })
    }

    /// Returns probability slice.
    #[must_use]
    pub fn probs(&self) -> &[f64] {
        &self.probs
    }

    /// Returns strategy length.
    #[must_use]
    pub fn len(&self) -> usize {
        self.probs.len()
    }

    /// Returns true when the strategy has no actions.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.probs.is_empty()
    }
}

impl StrategyProfile {
    /// Creates and validates a full strategy profile.
    pub fn new(spec: &GameSpec, strategies: Vec<MixedStrategy>) -> Result<Self, NashQError> {
        if strategies.len() != spec.num_players {
            return Err(NashQError::DimensionMismatch);
        }
        for (k, strategy) in strategies.iter().enumerate() {
            if strategy.len() != spec.action_counts[k] {
                return Err(NashQError::DimensionMismatch);
            }
            validate_simplex(strategy.probs(), spec.tolerance)?;
        }
        Ok(Self { strategies })
    }

    /// Creates a pure profile from a joint action tuple.
    pub fn pure(spec: &GameSpec, joint_action: &[usize]) -> Result<Self, NashQError> {
        spec.validate_joint_action(joint_action)?;
        let mut strategies = Vec::with_capacity(spec.num_players);
        for (k, &a_k) in joint_action.iter().enumerate() {
            strategies.push(MixedStrategy::pure(spec.action_counts[k], a_k)?);
        }
        Self::new(spec, strategies)
    }

    /// Returns slice of per-player strategies.
    #[must_use]
    pub fn strategies(&self) -> &[MixedStrategy] {
        &self.strategies
    }

    /// Returns probability mass assigned to one encoded joint action.
    pub fn joint_action_probability(
        &self,
        spec: &GameSpec,
        joint_action_index: usize,
    ) -> Result<f64, NashQError> {
        if self.strategies.len() != spec.num_players {
            return Err(NashQError::DimensionMismatch);
        }
        let joint_action = decode_joint_action(spec, joint_action_index)?;
        let mut p = 1.0_f64;
        for (k, &a_k) in joint_action.iter().enumerate() {
            let p_k = self.strategies[k]
                .probs()
                .get(a_k)
                .copied()
                .ok_or(NashQError::DimensionMismatch)?;
            p *= p_k;
        }
        if !p.is_finite() {
            return Err(NashQError::NonFiniteFloat);
        }
        Ok(p)
    }

    /// Computes expected payoff for one player at one state.
    pub fn expected_payoff(
        &self,
        spec: &GameSpec,
        q: &QTables,
        player: PlayerIndex,
        state: StateIndex,
    ) -> Result<f64, NashQError> {
        spec.validate_player(player)?;
        spec.validate_state(state)?;
        if q.shape().num_players != spec.num_players
            || q.shape().num_states != spec.num_states
            || q.shape().joint_action_count != spec.joint_action_count()
        {
            return Err(NashQError::DimensionMismatch);
        }

        let mut expected = 0.0_f64;
        for idx in 0..q.shape().joint_action_count {
            let p = self.joint_action_probability(spec, idx)?;
            let qv = q.get(player, state, idx)?;
            expected += p * qv;
        }

        if !expected.is_finite() {
            return Err(NashQError::NonFiniteFloat);
        }
        Ok(expected)
    }

    /// Computes expected payoffs for all players at one state.
    pub fn expected_payoffs(
        &self,
        spec: &GameSpec,
        q: &QTables,
        state: StateIndex,
    ) -> Result<Vec<f64>, NashQError> {
        spec.validate_state(state)?;
        let mut payoffs = Vec::with_capacity(spec.num_players);
        for player in 0..spec.num_players {
            payoffs.push(self.expected_payoff(spec, q, player, state)?);
        }
        Ok(payoffs)
    }
}

fn validate_simplex(probabilities: &[f64], tolerance: f64) -> Result<(), NashQError> {
    if probabilities.is_empty() {
        return Err(NashQError::ProbabilityInvalid);
    }
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(NashQError::InvalidTolerance);
    }
    if probabilities.iter().any(|p| !p.is_finite()) {
        return Err(NashQError::NonFiniteFloat);
    }
    if probabilities.iter().any(|p| *p < -tolerance) {
        return Err(NashQError::ProbabilityInvalid);
    }

    let sum: f64 = probabilities.iter().copied().sum();
    if (sum - 1.0).abs() > tolerance {
        return Err(NashQError::ProbabilityDoesNotSumToOne);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use proptest::prelude::*;

    fn two_player_spec() -> GameSpec {
        GameSpec::new(2, 1, vec![2, 2], 0.9, 1e-10).expect("valid spec")
    }

    #[test]
    fn mixed_strategy_accepts_valid_simplex() {
        let s = MixedStrategy::new(vec![0.2, 0.8], 2, 1e-10).expect("valid simplex");
        assert_eq!(s.len(), 2);
    }

    #[test]
    fn mixed_strategy_rejects_negative_probability() {
        let err = MixedStrategy::new(vec![-0.1, 1.1], 2, 1e-10).expect_err("must fail");
        assert_eq!(err, NashQError::ProbabilityInvalid);
    }

    #[test]
    fn mixed_strategy_rejects_sum_not_one() {
        let err = MixedStrategy::new(vec![0.2, 0.7], 2, 1e-10).expect_err("must fail");
        assert_eq!(err, NashQError::ProbabilityDoesNotSumToOne);
    }

    #[test]
    fn pure_strategy_is_one_hot() {
        let s = MixedStrategy::pure(3, 1).expect("pure");
        assert_eq!(s.probs(), &[0.0, 1.0, 0.0]);
    }

    #[test]
    fn pure_strategy_rejects_out_of_bounds_action() {
        let err = MixedStrategy::pure(3, 3).expect_err("must fail");
        assert_eq!(err, NashQError::JointActionOutOfBounds);
    }

    #[test]
    fn joint_probability_hand_checked() {
        let spec = two_player_spec();
        let p1 = MixedStrategy::new(vec![0.25, 0.75], 2, spec.tolerance).expect("s1");
        let p2 = MixedStrategy::new(vec![0.4, 0.6], 2, spec.tolerance).expect("s2");
        let profile = StrategyProfile::new(&spec, vec![p1, p2]).expect("profile");
        // little-endian encoding: [1,0] -> index 1
        let p = profile.joint_action_probability(&spec, 1).expect("prob");
        assert_abs_diff_eq!(p, 0.75 * 0.4, epsilon = 1e-12);
    }

    #[test]
    fn expected_payoff_pure_equals_q_entry() {
        let spec = two_player_spec();
        let mut q = QTables::zeros(&spec).expect("q");
        q.set(0, 0, 0, 5.0).expect("set");
        q.set(0, 0, 1, 6.0).expect("set");
        q.set(0, 0, 2, 7.0).expect("set");
        q.set(0, 0, 3, 8.0).expect("set");

        let profile = StrategyProfile::pure(&spec, &[1, 1]).expect("pure profile");
        let expected = profile.expected_payoff(&spec, &q, 0, 0).expect("expected");
        assert_abs_diff_eq!(expected, 8.0, epsilon = 1e-12);
    }

    #[test]
    fn expected_payoff_mixed_hand_checked() {
        let spec = two_player_spec();
        let mut q = QTables::zeros(&spec).expect("q");
        // player 0, state 0, entries [q00,q10,q01,q11] by little-endian index
        q.set(0, 0, 0, 1.0).expect("set"); // [0,0]
        q.set(0, 0, 1, 2.0).expect("set"); // [1,0]
        q.set(0, 0, 2, 3.0).expect("set"); // [0,1]
        q.set(0, 0, 3, 4.0).expect("set"); // [1,1]

        let p1 = MixedStrategy::new(vec![0.5, 0.5], 2, spec.tolerance).expect("s1");
        let p2 = MixedStrategy::new(vec![0.25, 0.75], 2, spec.tolerance).expect("s2");
        let profile = StrategyProfile::new(&spec, vec![p1, p2]).expect("profile");
        let expected = profile.expected_payoff(&spec, &q, 0, 0).expect("expected");
        // 0.125*1 + 0.125*2 + 0.375*3 + 0.375*4 = 3.0
        assert_abs_diff_eq!(expected, 3.0, epsilon = 1e-12);
    }

    #[test]
    fn profile_rejects_wrong_player_count() {
        let spec = two_player_spec();
        let s = MixedStrategy::new(vec![1.0, 0.0], 2, spec.tolerance).expect("s");
        let err = StrategyProfile::new(&spec, vec![s]).expect_err("must fail");
        assert_eq!(err, NashQError::DimensionMismatch);
    }

    proptest! {
        #[test]
        fn joint_probabilities_sum_to_one(p in 0.0f64..1.0, qv in 0.0f64..1.0) {
            let spec = two_player_spec();
            let s0 = MixedStrategy::new(vec![p, 1.0 - p], 2, spec.tolerance).expect("s0");
            let s1 = MixedStrategy::new(vec![qv, 1.0 - qv], 2, spec.tolerance).expect("s1");
            let profile = StrategyProfile::new(&spec, vec![s0, s1]).expect("profile");
            let mut sum = 0.0;
            for idx in 0..spec.joint_action_count() {
                sum += profile.joint_action_probability(&spec, idx).expect("prob");
            }
            prop_assert!((sum - 1.0).abs() <= 1e-10);
        }

        #[test]
        fn pure_profile_has_single_joint_action_mass_one(a0 in 1usize..5, a1 in 1usize..5, x0 in 0usize..5, x1 in 0usize..5) {
            let spec = GameSpec::new(2, 1, vec![a0, a1], 0.9, 1e-10).expect("spec");
            let joint_action = vec![x0 % a0, x1 % a1];
            let expected_index = crate::table::encode_joint_action(&spec, &joint_action).expect("encode");
            let profile = StrategyProfile::pure(&spec, &joint_action).expect("pure profile");
            let mut ones = 0usize;
            for idx in 0..spec.joint_action_count() {
                let p = profile.joint_action_probability(&spec, idx).expect("prob");
                if (p - 1.0).abs() <= 1e-12 {
                    ones += 1;
                    prop_assert_eq!(idx, expected_index);
                } else {
                    prop_assert!(p.abs() <= 1e-12);
                }
            }
            prop_assert_eq!(ones, 1);
        }

        #[test]
        fn expected_payoff_between_min_and_max_q_entry(
            qvals in proptest::collection::vec(-100.0f64..100.0f64, 4),
            p in 0.0f64..1.0,
            qv in 0.0f64..1.0
        ) {
            let spec = two_player_spec();
            let mut q = QTables::zeros(&spec).expect("q");
            for (idx, v) in qvals.iter().copied().enumerate() {
                q.set(0, 0, idx, v).expect("set");
            }
            let s0 = MixedStrategy::new(vec![p, 1.0 - p], 2, spec.tolerance).expect("s0");
            let s1 = MixedStrategy::new(vec![qv, 1.0 - qv], 2, spec.tolerance).expect("s1");
            let profile = StrategyProfile::new(&spec, vec![s0, s1]).expect("profile");
            let e = profile.expected_payoff(&spec, &q, 0, 0).expect("expected");
            let min_v = qvals.iter().copied().fold(f64::INFINITY, f64::min);
            let max_v = qvals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            prop_assert!(e >= min_v - 1e-10);
            prop_assert!(e <= max_v + 1e-10);
        }
    }
}
