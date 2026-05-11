use thiserror::Error;

/// State index type.
pub type StateId = usize;
/// Action index type.
pub type ActionId = usize;

/// Learning hyperparameters.
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LearningParams {
    pub alpha: f64,
    pub gamma: f64,
    pub epsilon: f64,
}

/// One environment transition sample.
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transition {
    pub state: StateId,
    pub action: ActionId,
    pub reward: f64,
    pub next_state: StateId,
    pub done: bool,
}

/// Number of actions for each state.
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionLayout {
    pub actions_per_state: Vec<usize>,
}

/// Optimal action sets per state.
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptimalActions {
    pub actions: Vec<Vec<ActionId>>,
}

/// Whether a chosen action is optimal or suboptimal in a state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionClass {
    Optimal,
    Suboptimal,
}

/// Which Q-table is updated in a HetUp step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveTable {
    Table1,
    Table2,
}

/// Which target estimator is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetKind {
    Overestimate,
    Underestimate,
}

/// Per-step update report.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepReport {
    pub active_table: ActiveTable,
    pub action_class: ActionClass,
    pub target_kind: TargetKind,
    pub old_value: f64,
    pub target: f64,
    pub new_value: f64,
}

/// Crate-wide errors.
#[derive(Debug, Error, Clone, PartialEq)]
pub enum HetUpError {
    #[error("invalid parameter")]
    InvalidParameter,
    #[error("invalid float")]
    InvalidFloat,
    #[error("empty state space")]
    EmptyStateSpace,
    #[error("empty action set")]
    EmptyActionSet,
    #[error("invalid state")]
    InvalidState,
    #[error("invalid action")]
    InvalidAction,
    #[error("dimension mismatch")]
    DimensionMismatch,
    #[error("empty optimal action set")]
    EmptyOptimalActionSet,
    #[error("missing suboptimal action")]
    MissingSuboptimalAction,
}

impl ActionLayout {
    /// Validate state/action layout constraints.
    pub fn validate(&self) -> Result<(), HetUpError> {
        if self.actions_per_state.is_empty() {
            return Err(HetUpError::EmptyStateSpace);
        }
        for &n_actions in &self.actions_per_state {
            if n_actions == 0 {
                return Err(HetUpError::EmptyActionSet);
            }
        }
        Ok(())
    }

    /// Number of states.
    pub fn n_states(&self) -> usize {
        self.actions_per_state.len()
    }
}

impl OptimalActions {
    /// Validate optimal action sets against an action layout.
    pub fn validate(&self, layout: &ActionLayout) -> Result<(), HetUpError> {
        layout.validate()?;
        if self.actions.len() != layout.n_states() {
            return Err(HetUpError::DimensionMismatch);
        }
        for (state, optimal_set) in self.actions.iter().enumerate() {
            if optimal_set.is_empty() {
                return Err(HetUpError::EmptyOptimalActionSet);
            }
            let n_actions = layout.actions_per_state[state];
            for &action in optimal_set {
                if action >= n_actions {
                    return Err(HetUpError::InvalidAction);
                }
            }
        }
        Ok(())
    }

    /// True when `action` belongs to the known optimal action set at `state`.
    pub fn is_optimal(&self, state: StateId, action: ActionId) -> Option<bool> {
        self.actions.get(state).map(|set| set.contains(&action))
    }
}

/// Validate learning parameters.
pub fn validate_params(params: &LearningParams) -> Result<(), HetUpError> {
    if !params.alpha.is_finite() {
        return Err(HetUpError::InvalidFloat);
    }
    if !params.gamma.is_finite() {
        return Err(HetUpError::InvalidFloat);
    }
    if !params.epsilon.is_finite() {
        return Err(HetUpError::InvalidFloat);
    }
    if !((0.0..=1.0).contains(&params.alpha) && params.alpha > 0.0) {
        return Err(HetUpError::InvalidParameter);
    }
    if !(0.0..=1.0).contains(&params.gamma) {
        return Err(HetUpError::InvalidParameter);
    }
    if !(0.0..=1.0).contains(&params.epsilon) {
        return Err(HetUpError::InvalidParameter);
    }
    Ok(())
}

/// Validate a state index in the layout.
pub fn validate_state(layout: &ActionLayout, state: StateId) -> Result<(), HetUpError> {
    layout.validate()?;
    if state >= layout.n_states() {
        return Err(HetUpError::InvalidState);
    }
    Ok(())
}

/// Validate a state-action index pair in the layout.
pub fn validate_action(
    layout: &ActionLayout,
    state: StateId,
    action: ActionId,
) -> Result<(), HetUpError> {
    validate_state(layout, state)?;
    let n_actions = layout.actions_per_state[state];
    if action >= n_actions {
        return Err(HetUpError::InvalidAction);
    }
    Ok(())
}

/// Validate one transition against layout/domain constraints.
pub fn validate_transition(
    layout: &ActionLayout,
    transition: &Transition,
) -> Result<(), HetUpError> {
    validate_action(layout, transition.state, transition.action)?;
    if !transition.reward.is_finite() {
        return Err(HetUpError::InvalidFloat);
    }
    if !transition.done {
        validate_state(layout, transition.next_state)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_layout() -> ActionLayout {
        ActionLayout {
            actions_per_state: vec![1],
        }
    }

    #[test]
    fn valid_params_are_accepted() {
        let params = LearningParams {
            alpha: 0.1,
            gamma: 1.0,
            epsilon: 0.05,
        };
        assert!(validate_params(&params).is_ok());
    }

    #[test]
    fn reject_zero_alpha() {
        let params = LearningParams {
            alpha: 0.0,
            gamma: 1.0,
            epsilon: 0.05,
        };
        assert!(matches!(
            validate_params(&params),
            Err(HetUpError::InvalidParameter)
        ));
    }

    #[test]
    fn reject_nan_reward() {
        let transition = Transition {
            state: 0,
            action: 0,
            reward: f64::NAN,
            next_state: 0,
            done: true,
        };
        assert!(matches!(
            validate_transition(&minimal_layout(), &transition),
            Err(HetUpError::InvalidFloat)
        ));
    }

    #[test]
    fn accept_minimal_layout() {
        assert!(minimal_layout().validate().is_ok());
    }

    #[test]
    fn reject_empty_state_space() {
        let layout = ActionLayout {
            actions_per_state: vec![],
        };
        assert!(matches!(
            layout.validate(),
            Err(HetUpError::EmptyStateSpace)
        ));
    }

    #[test]
    fn reject_empty_action_set() {
        let layout = ActionLayout {
            actions_per_state: vec![1, 0],
        };
        assert!(matches!(layout.validate(), Err(HetUpError::EmptyActionSet)));
    }

    #[test]
    fn reject_epsilon_above_one() {
        let params = LearningParams {
            alpha: 0.1,
            gamma: 0.9,
            epsilon: 1.00001,
        };
        assert!(matches!(
            validate_params(&params),
            Err(HetUpError::InvalidParameter)
        ));
    }

    #[test]
    fn accept_boundary_gamma_one() {
        let params = LearningParams {
            alpha: 0.1,
            gamma: 1.0,
            epsilon: 0.1,
        };
        assert!(validate_params(&params).is_ok());
    }

    #[test]
    fn reject_infinite_alpha() {
        let params = LearningParams {
            alpha: f64::INFINITY,
            gamma: 0.9,
            epsilon: 0.1,
        };
        assert!(matches!(
            validate_params(&params),
            Err(HetUpError::InvalidFloat)
        ));
    }
}
