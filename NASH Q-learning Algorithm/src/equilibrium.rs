use crate::core::{GameSpec, NashQError, StateIndex};
use crate::strategy::StrategyProfile;
use crate::table::{QTables, decode_joint_action, encode_joint_action};

/// Equilibrium category returned by a solver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EquilibriumKind {
    /// Pure global optimum.
    PureGlobalOptimum,
    /// Pure saddle equilibrium.
    PureSaddle,
    /// Pure Nash equilibrium (without stronger global/saddle criteria).
    PureNash,
    /// User-defined / external equilibrium class.
    Custom,
}

/// Full equilibrium result at one state.
#[derive(Clone, Debug, PartialEq)]
pub struct EquilibriumProfile {
    /// Selected equilibrium kind.
    pub kind: EquilibriumKind,
    /// Solved state.
    pub state: usize,
    /// Strategy profile at this state.
    pub strategy_profile: StrategyProfile,
    /// Expected payoffs under `strategy_profile`, one per player.
    pub payoffs: Vec<f64>,
    /// Encoded joint action index when solver selected a pure profile.
    pub selected_joint_action_index: Option<usize>,
}

impl EquilibriumProfile {
    /// Basic profile validation against game dimensions and numeric constraints.
    pub fn validate(&self, spec: &GameSpec) -> Result<(), NashQError> {
        if self.state >= spec.num_states {
            return Err(NashQError::StateOutOfBounds);
        }
        if self.payoffs.len() != spec.num_players {
            return Err(NashQError::DimensionMismatch);
        }
        if self.payoffs.iter().any(|v| !v.is_finite()) {
            return Err(NashQError::NonFiniteFloat);
        }
        StrategyProfile::new(spec, self.strategy_profile.strategies().to_vec())?;
        Ok(())
    }
}

/// Equilibrium solver contract.
pub trait EquilibriumSolver {
    /// Solves an equilibrium for `state`.
    fn solve(
        &self,
        spec: &GameSpec,
        q: &QTables,
        state: usize,
    ) -> Result<EquilibriumProfile, NashQError>;
}

/// Deterministic pure-equilibrium scan mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PureEquilibriumMode {
    /// Select a pure global optimum.
    GlobalOptimum,
    /// Select a pure saddle point.
    Saddle,
    /// Select a pure Nash equilibrium.
    NashOnly,
}

/// Deterministic pure-equilibrium scanner.
#[derive(Clone, Debug)]
pub struct PureEquilibriumScanner {
    /// Selection mode.
    pub mode: PureEquilibriumMode,
}

impl PureEquilibriumScanner {
    /// Creates a scanner with selected mode.
    #[must_use]
    pub fn new(mode: PureEquilibriumMode) -> Self {
        Self { mode }
    }
}

impl EquilibriumSolver for PureEquilibriumScanner {
    fn solve(
        &self,
        spec: &GameSpec,
        q: &QTables,
        state: StateIndex,
    ) -> Result<EquilibriumProfile, NashQError> {
        spec.validate_state(state)?;
        validate_q_shape(spec, q)?;

        let joint_count = q.shape().joint_action_count;
        let mut selected: Option<usize> = None;

        for idx in 0..joint_count {
            let ok = match self.mode {
                PureEquilibriumMode::GlobalOptimum => is_pure_global_optimum(spec, q, state, idx)?,
                PureEquilibriumMode::Saddle => is_pure_saddle(spec, q, state, idx)?,
                PureEquilibriumMode::NashOnly => is_pure_nash(spec, q, state, idx)?,
            };
            if ok {
                selected = Some(idx);
                break; // deterministic ascending tie-break
            }
        }

        let idx = selected.ok_or(NashQError::NoEquilibriumFound)?;
        let joint_action = decode_joint_action(spec, idx)?;
        let strategy_profile = StrategyProfile::pure(spec, &joint_action)?;

        let mut payoffs = Vec::with_capacity(spec.num_players);
        for k in 0..spec.num_players {
            payoffs.push(q.get(k, state, idx)?);
        }
        if payoffs.iter().any(|v| !v.is_finite()) {
            return Err(NashQError::NonFiniteFloat);
        }

        let profile = EquilibriumProfile {
            kind: match self.mode {
                PureEquilibriumMode::GlobalOptimum => EquilibriumKind::PureGlobalOptimum,
                PureEquilibriumMode::Saddle => EquilibriumKind::PureSaddle,
                PureEquilibriumMode::NashOnly => EquilibriumKind::PureNash,
            },
            state,
            strategy_profile,
            payoffs,
            selected_joint_action_index: Some(idx),
        };
        profile.validate(spec)?;
        Ok(profile)
    }
}

fn validate_q_shape(spec: &GameSpec, q: &QTables) -> Result<(), NashQError> {
    let shape = q.shape();
    if shape.num_players != spec.num_players
        || shape.num_states != spec.num_states
        || shape.joint_action_count != spec.joint_action_count()
    {
        return Err(NashQError::DimensionMismatch);
    }
    Ok(())
}

fn is_pure_nash(
    spec: &GameSpec,
    q: &QTables,
    state: StateIndex,
    candidate_idx: usize,
) -> Result<bool, NashQError> {
    let a_star = decode_joint_action(spec, candidate_idx)?;

    for k in 0..spec.num_players {
        let v_star = q.get(k, state, candidate_idx)?;
        for b_k in 0..spec.action_counts[k] {
            let mut alt = a_star.clone();
            alt[k] = b_k;
            let alt_idx = encode_joint_action(spec, &alt)?;
            let v_alt = q.get(k, state, alt_idx)?;
            if v_star + spec.tolerance < v_alt {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn is_pure_global_optimum(
    spec: &GameSpec,
    q: &QTables,
    state: StateIndex,
    candidate_idx: usize,
) -> Result<bool, NashQError> {
    let joint_count = q.shape().joint_action_count;
    for k in 0..spec.num_players {
        let v_star = q.get(k, state, candidate_idx)?;
        for idx in 0..joint_count {
            let v = q.get(k, state, idx)?;
            if v_star + spec.tolerance < v {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn is_pure_saddle(
    spec: &GameSpec,
    q: &QTables,
    state: StateIndex,
    candidate_idx: usize,
) -> Result<bool, NashQError> {
    if !is_pure_nash(spec, q, state, candidate_idx)? {
        return Ok(false);
    }

    let a_star = decode_joint_action(spec, candidate_idx)?;
    let joint_count = q.shape().joint_action_count;

    for k in 0..spec.num_players {
        let v_star = q.get(k, state, candidate_idx)?;
        for idx in 0..joint_count {
            let alt = decode_joint_action(spec, idx)?;
            if alt[k] != a_star[k] {
                continue;
            }
            let v_alt = q.get(k, state, idx)?;
            if v_star > v_alt + spec.tolerance {
                return Ok(false);
            }
        }
    }
    Ok(true)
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
    fn finds_global_optimum_game1() {
        let spec = two_player_spec();
        let mut q = QTables::zeros(&spec).expect("q");
        // Game 1: unique global optimum at [0,0] index 0 with payoffs (10,9)
        q.set(0, 0, 0, 10.0).expect("set");
        q.set(0, 0, 1, 0.0).expect("set");
        q.set(0, 0, 2, 3.0).expect("set");
        q.set(0, 0, 3, -1.0).expect("set");
        q.set(1, 0, 0, 9.0).expect("set");
        q.set(1, 0, 1, 3.0).expect("set");
        q.set(1, 0, 2, 0.0).expect("set");
        q.set(1, 0, 3, 2.0).expect("set");

        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
        let profile = solver.solve(&spec, &q, 0).expect("solve");
        assert_eq!(profile.kind, EquilibriumKind::PureGlobalOptimum);
        assert_eq!(profile.selected_joint_action_index, Some(0));
    }

    #[test]
    fn finds_saddle_game2() {
        let spec = two_player_spec();
        let mut q = QTables::zeros(&spec).expect("q");
        // Constructed game: unique pure saddle at [1,1] (index 3).
        q.set(0, 0, 0, 5.0).expect("set");
        q.set(0, 0, 1, 2.0).expect("set");
        q.set(0, 0, 2, 2.0).expect("set");
        q.set(0, 0, 3, 2.0).expect("set");
        q.set(1, 0, 0, 5.0).expect("set");
        q.set(1, 0, 1, 2.0).expect("set");
        q.set(1, 0, 2, 2.0).expect("set");
        q.set(1, 0, 3, 2.0).expect("set");

        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::Saddle);
        let profile = solver.solve(&spec, &q, 0).expect("solve");
        assert_eq!(profile.kind, EquilibriumKind::PureSaddle);
        assert_eq!(profile.selected_joint_action_index, Some(3));
    }

    #[test]
    fn deterministic_tie_break_global() {
        let spec = two_player_spec();
        let mut q = QTables::zeros(&spec).expect("q");
        for idx in 0..4 {
            q.set(0, 0, idx, 1.0).expect("set");
            q.set(1, 0, idx, 1.0).expect("set");
        }
        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
        let profile = solver.solve(&spec, &q, 0).expect("solve");
        assert_eq!(profile.selected_joint_action_index, Some(0));
    }

    #[test]
    fn global_mode_rejects_game_without_common_argmax() {
        let spec = two_player_spec();
        let mut q = QTables::zeros(&spec).expect("q");
        // Player 0 prefers index 0, player 1 prefers index 3.
        q.set(0, 0, 0, 2.0).expect("set");
        q.set(0, 0, 1, 1.0).expect("set");
        q.set(0, 0, 2, 1.0).expect("set");
        q.set(0, 0, 3, 0.0).expect("set");
        q.set(1, 0, 0, 0.0).expect("set");
        q.set(1, 0, 1, 1.0).expect("set");
        q.set(1, 0, 2, 1.0).expect("set");
        q.set(1, 0, 3, 2.0).expect("set");

        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
        let err = solver.solve(&spec, &q, 0).expect_err("must fail");
        assert_eq!(err, NashQError::NoEquilibriumFound);
    }

    #[test]
    fn is_pure_nash_detects_unilateral_deviation() {
        let spec = two_player_spec();
        let mut q = QTables::zeros(&spec).expect("q");
        // Candidate index 0 fails for player 0 due to beneficial deviation to index 1.
        q.set(0, 0, 0, 0.0).expect("set");
        q.set(0, 0, 1, 1.0).expect("set");
        q.set(0, 0, 2, 0.0).expect("set");
        q.set(0, 0, 3, 0.0).expect("set");
        q.set(1, 0, 0, 0.0).expect("set");
        q.set(1, 0, 1, 0.0).expect("set");
        q.set(1, 0, 2, 0.0).expect("set");
        q.set(1, 0, 3, 0.0).expect("set");

        assert!(!is_pure_nash(&spec, &q, 0, 0).expect("check"));
    }

    #[test]
    fn saddle_rejects_when_opponent_deviation_condition_fails() {
        let spec = two_player_spec();
        let mut q = QTables::zeros(&spec).expect("q");
        // Candidate index 3 is pure Nash but fails saddle 2nd inequality for player 0.
        q.set(0, 0, 0, 0.0).expect("set");
        q.set(0, 0, 1, 0.0).expect("set");
        q.set(0, 0, 2, 1.0).expect("set"); // same own action as idx3 for player0
        q.set(0, 0, 3, 0.5).expect("set");
        q.set(1, 0, 0, 0.0).expect("set");
        q.set(1, 0, 1, 1.0).expect("set");
        q.set(1, 0, 2, 0.0).expect("set");
        q.set(1, 0, 3, 0.5).expect("set");

        assert!(!is_pure_saddle(&spec, &q, 0, 3).expect("check"));
    }

    #[test]
    fn single_player_global_matches_argmax() {
        let spec = GameSpec::new(1, 1, vec![4], 0.9, 1e-10).expect("spec");
        let mut q = QTables::zeros(&spec).expect("q");
        q.set(0, 0, 0, 1.0).expect("set");
        q.set(0, 0, 1, 3.0).expect("set");
        q.set(0, 0, 2, 3.0).expect("set");
        q.set(0, 0, 3, 2.0).expect("set");

        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
        let profile = solver.solve(&spec, &q, 0).expect("solve");
        // Smallest argmax tie-break.
        assert_eq!(profile.selected_joint_action_index, Some(1));
    }

    #[test]
    fn solve_rejects_invalid_state() {
        let spec = two_player_spec();
        let q = QTables::zeros(&spec).expect("q");
        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::NashOnly);
        let err = solver.solve(&spec, &q, 1).expect_err("invalid state");
        assert_eq!(err, NashQError::StateOutOfBounds);
    }

    #[test]
    fn equilibrium_profile_strategy_is_valid_simplex() {
        let spec = two_player_spec();
        let mut q = QTables::zeros(&spec).expect("q");
        for idx in 0..4 {
            q.set(0, 0, idx, 1.0).expect("set");
            q.set(1, 0, idx, 1.0).expect("set");
        }
        let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
        let profile = solver.solve(&spec, &q, 0).expect("solve");
        for s in profile.strategy_profile.strategies() {
            let sum: f64 = s.probs().iter().copied().sum();
            assert_abs_diff_eq!(sum, 1.0, epsilon = spec.tolerance);
        }
    }

    proptest! {
        #[test]
        fn prop_selected_global_optimum_is_playerwise_max(
            q0 in proptest::collection::vec(-10.0f64..10.0f64, 4),
            q1 in proptest::collection::vec(-10.0f64..10.0f64, 4),
        ) {
            let spec = two_player_spec();
            let mut q = QTables::zeros(&spec).expect("q");
            for i in 0..4 {
                q.set(0, 0, i, q0[i]).expect("set");
                q.set(1, 0, i, q1[i]).expect("set");
            }
            let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
            if let Ok(profile) = solver.solve(&spec, &q, 0) {
                let idx = profile.selected_joint_action_index.expect("pure idx");
                for k in 0..spec.num_players {
                    let v = q.get(k, 0, idx).expect("get");
                    for j in 0..4 {
                        let alt = q.get(k, 0, j).expect("get");
                        prop_assert!(v + spec.tolerance >= alt);
                    }
                }
            }
        }

        #[test]
        fn prop_selected_pure_nash_has_no_improving_unilateral_deviation(
            q0 in proptest::collection::vec(-10.0f64..10.0f64, 4),
            q1 in proptest::collection::vec(-10.0f64..10.0f64, 4),
        ) {
            let spec = two_player_spec();
            let mut q = QTables::zeros(&spec).expect("q");
            for i in 0..4 {
                q.set(0, 0, i, q0[i]).expect("set");
                q.set(1, 0, i, q1[i]).expect("set");
            }
            let solver = PureEquilibriumScanner::new(PureEquilibriumMode::NashOnly);
            if let Ok(profile) = solver.solve(&spec, &q, 0) {
                let idx = profile.selected_joint_action_index.expect("pure idx");
                prop_assert!(is_pure_nash(&spec, &q, 0, idx).expect("check"));
            }
        }

        #[test]
        fn prop_one_player_global_selects_smallest_argmax(
            vals in proptest::collection::vec(-100.0f64..100.0f64, 6)
        ) {
            let spec = GameSpec::new(1, 1, vec![6], 0.9, 1e-10).expect("spec");
            let mut q = QTables::zeros(&spec).expect("q");
            for (i, v) in vals.iter().copied().enumerate() {
                q.set(0, 0, i, v).expect("set");
            }
            let solver = PureEquilibriumScanner::new(PureEquilibriumMode::GlobalOptimum);
            let profile = solver.solve(&spec, &q, 0).expect("solve");
            let idx = profile.selected_joint_action_index.expect("idx");
            let max_v = vals.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let mut smallest_argmax = 0usize;
            for (i, v) in vals.iter().copied().enumerate() {
                if (v - max_v).abs() <= spec.tolerance {
                    smallest_argmax = i;
                    break;
                }
            }
            prop_assert_eq!(idx, smallest_argmax);
        }
    }
}
