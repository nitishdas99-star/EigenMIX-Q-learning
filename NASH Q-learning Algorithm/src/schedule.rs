use crate::core::{GameSpec, NashQError, validate_learning_rate};

/// Deterministic learning-rate schedules.
#[derive(Clone, Debug, PartialEq)]
pub enum LearningRateSchedule {
    /// Constant learning rate: `alpha_t = c`.
    Constant(f64),
    /// Inverse-visit schedule: `alpha_t(s,a) = 1 / N_t(s,a)`.
    InverseVisit,
    /// Power-law schedule: `alpha_t(s,a) = c / N_t(s,a)^omega`.
    PowerLaw { coefficient: f64, exponent: f64 },
}

/// Dense visit counters indexed by `(state, joint_action_index)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VisitCounters {
    num_states: usize,
    joint_action_count: usize,
    counts: Vec<u64>,
}

impl LearningRateSchedule {
    /// Validates schedule parameters.
    pub fn validate(&self) -> Result<(), NashQError> {
        match self {
            Self::Constant(c) => validate_learning_rate(*c),
            Self::InverseVisit => Ok(()),
            Self::PowerLaw {
                coefficient,
                exponent,
            } => {
                if !(coefficient.is_finite() && 0.0 < *coefficient && *coefficient <= 1.0) {
                    return Err(NashQError::InvalidLearningRate);
                }
                if !(exponent.is_finite() && 0.5 < *exponent && *exponent <= 1.0) {
                    return Err(NashQError::InvalidLearningRate);
                }
                Ok(())
            }
        }
    }

    /// Returns learning rate for already incremented visit count (`N_t >= 1`).
    pub fn rate_for_visit_count(&self, visits_after_increment: u64) -> Result<f64, NashQError> {
        self.validate()?;
        if visits_after_increment == 0 {
            return Err(NashQError::InvalidLearningRate);
        }

        let n = visits_after_increment as f64;
        let rate = match self {
            Self::Constant(c) => *c,
            Self::InverseVisit => 1.0 / n,
            Self::PowerLaw {
                coefficient,
                exponent,
            } => *coefficient / n.powf(*exponent),
        };

        if !rate.is_finite() {
            return Err(NashQError::NonFiniteFloat);
        }
        validate_learning_rate(rate)?;
        Ok(rate)
    }
}

impl VisitCounters {
    /// Allocates zero visit counters with shape `[num_states][joint_action_count]`.
    pub fn zeros(spec: &GameSpec) -> Result<Self, NashQError> {
        let joint_action_count = spec.joint_action_count();
        let len = spec
            .num_states
            .checked_mul(joint_action_count)
            .ok_or(NashQError::CounterOverflow)?;
        Ok(Self {
            num_states: spec.num_states,
            joint_action_count,
            counts: vec![0_u64; len],
        })
    }

    /// Returns visit count for `(state, joint_action_index)`.
    pub fn get(
        &self,
        spec: &GameSpec,
        state: usize,
        joint_action_index: usize,
    ) -> Result<u64, NashQError> {
        self.validate_shape(spec)?;
        let offset = self.offset(spec, state, joint_action_index)?;
        self.counts
            .get(offset)
            .copied()
            .ok_or(NashQError::CounterOverflow)
    }

    /// Increments and returns updated visit count for `(state, joint_action_index)`.
    pub fn increment(
        &mut self,
        spec: &GameSpec,
        state: usize,
        joint_action_index: usize,
    ) -> Result<u64, NashQError> {
        self.validate_shape(spec)?;
        let offset = self.offset(spec, state, joint_action_index)?;
        let entry = self
            .counts
            .get_mut(offset)
            .ok_or(NashQError::CounterOverflow)?;
        *entry = entry.checked_add(1).ok_or(NashQError::CounterOverflow)?;
        Ok(*entry)
    }

    /// Increments first, then computes and returns schedule rate.
    pub fn next_rate(
        &mut self,
        spec: &GameSpec,
        schedule: &LearningRateSchedule,
        state: usize,
        joint_action_index: usize,
    ) -> Result<f64, NashQError> {
        let visits_after_increment = self.increment(spec, state, joint_action_index)?;
        schedule.rate_for_visit_count(visits_after_increment)
    }

    fn validate_shape(&self, spec: &GameSpec) -> Result<(), NashQError> {
        if self.num_states != spec.num_states
            || self.joint_action_count != spec.joint_action_count()
        {
            return Err(NashQError::DimensionMismatch);
        }
        Ok(())
    }

    fn offset(
        &self,
        spec: &GameSpec,
        state: usize,
        joint_action_index: usize,
    ) -> Result<usize, NashQError> {
        spec.validate_state(state)?;
        if joint_action_index >= self.joint_action_count {
            return Err(NashQError::JointActionOutOfBounds);
        }
        state
            .checked_mul(self.joint_action_count)
            .and_then(|x| x.checked_add(joint_action_index))
            .ok_or(NashQError::CounterOverflow)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use proptest::prelude::*;

    fn spec() -> GameSpec {
        GameSpec::new(2, 3, vec![2, 2], 0.9, 1e-10).expect("spec")
    }

    #[test]
    fn constant_schedule_returns_constant() {
        let s = LearningRateSchedule::Constant(0.3);
        let a1 = s.rate_for_visit_count(1).expect("rate");
        let a9 = s.rate_for_visit_count(9).expect("rate");
        assert_abs_diff_eq!(a1, 0.3, epsilon = 1e-12);
        assert_abs_diff_eq!(a9, 0.3, epsilon = 1e-12);
    }

    #[test]
    fn constant_schedule_rejects_negative() {
        let s = LearningRateSchedule::Constant(-0.1);
        let err = s.validate().expect_err("invalid");
        assert_eq!(err, NashQError::InvalidLearningRate);
    }

    #[test]
    fn constant_schedule_accepts_zero_and_one() {
        assert!(LearningRateSchedule::Constant(0.0).validate().is_ok());
        assert!(LearningRateSchedule::Constant(1.0).validate().is_ok());
    }

    #[test]
    fn inverse_visit_hand_checked() {
        let s = LearningRateSchedule::InverseVisit;
        assert_abs_diff_eq!(
            s.rate_for_visit_count(1).expect("rate"),
            1.0,
            epsilon = 1e-12
        );
        assert_abs_diff_eq!(
            s.rate_for_visit_count(2).expect("rate"),
            0.5,
            epsilon = 1e-12
        );
        assert_abs_diff_eq!(
            s.rate_for_visit_count(10).expect("rate"),
            0.1,
            epsilon = 1e-12
        );
    }

    #[test]
    fn power_law_hand_checked() {
        let s = LearningRateSchedule::PowerLaw {
            coefficient: 1.0,
            exponent: 1.0,
        };
        assert_abs_diff_eq!(
            s.rate_for_visit_count(1).expect("rate"),
            1.0,
            epsilon = 1e-12
        );
        assert_abs_diff_eq!(
            s.rate_for_visit_count(4).expect("rate"),
            0.25,
            epsilon = 1e-12
        );
    }

    #[test]
    fn visit_counter_increment_only_one_entry() {
        let spec = spec();
        let mut vc = VisitCounters::zeros(&spec).expect("zeros");
        vc.increment(&spec, 1, 2).expect("inc");
        for s in 0..spec.num_states {
            for j in 0..spec.joint_action_count() {
                let c = vc.get(&spec, s, j).expect("get");
                if s == 1 && j == 2 {
                    assert_eq!(c, 1);
                } else {
                    assert_eq!(c, 0);
                }
            }
        }
    }

    #[test]
    fn next_rate_increments_before_rate() {
        let spec = spec();
        let mut vc = VisitCounters::zeros(&spec).expect("zeros");
        let schedule = LearningRateSchedule::InverseVisit;
        let a1 = vc.next_rate(&spec, &schedule, 0, 0).expect("rate");
        let a2 = vc.next_rate(&spec, &schedule, 0, 0).expect("rate");
        assert_abs_diff_eq!(a1, 1.0, epsilon = 1e-12);
        assert_abs_diff_eq!(a2, 0.5, epsilon = 1e-12);
    }

    #[test]
    fn counter_rejects_invalid_state() {
        let spec = spec();
        let vc = VisitCounters::zeros(&spec).expect("zeros");
        let err = vc
            .get(&spec, spec.num_states, 0)
            .expect_err("invalid state");
        assert_eq!(err, NashQError::StateOutOfBounds);
    }

    #[test]
    fn counter_rejects_invalid_joint_index() {
        let spec = spec();
        let mut vc = VisitCounters::zeros(&spec).expect("zeros");
        let err = vc
            .increment(&spec, 0, spec.joint_action_count())
            .expect_err("invalid index");
        assert_eq!(err, NashQError::JointActionOutOfBounds);
    }

    proptest! {
        #[test]
        fn prop_inverse_and_power_rates_finite_bounded_non_increasing(n in 1u64..10000) {
            let inv = LearningRateSchedule::InverseVisit;
            let pow = LearningRateSchedule::PowerLaw { coefficient: 0.8, exponent: 0.75 };

            let r_inv_n = inv.rate_for_visit_count(n).expect("rate");
            let r_inv_next = inv.rate_for_visit_count(n + 1).expect("rate");
            prop_assert!(r_inv_n.is_finite());
            prop_assert!((0.0..=1.0).contains(&r_inv_n));
            prop_assert!(r_inv_next <= r_inv_n + 1e-15);

            let r_pow_n = pow.rate_for_visit_count(n).expect("rate");
            let r_pow_next = pow.rate_for_visit_count(n + 1).expect("rate");
            prop_assert!(r_pow_n.is_finite());
            prop_assert!((0.0..=1.0).contains(&r_pow_n));
            prop_assert!(r_pow_next <= r_pow_n + 1e-15);
        }

        #[test]
        fn prop_total_counts_equal_successful_increments(
            states in 1usize..6,
            actions in 1usize..6,
            steps in 1usize..200,
        ) {
            let spec = GameSpec::new(1, states, vec![actions], 0.9, 1e-10).expect("spec");
            let mut vc = VisitCounters::zeros(&spec).expect("zeros");
            let mut successful = 0usize;
            for t in 0..steps {
                let s = t % states;
                let j = t % actions;
                if vc.increment(&spec, s, j).is_ok() {
                    successful += 1;
                }
            }

            let mut total = 0u64;
            for s in 0..states {
                for j in 0..actions {
                    total += vc.get(&spec, s, j).expect("get");
                }
            }
            prop_assert_eq!(total as usize, successful);
        }
    }
}
