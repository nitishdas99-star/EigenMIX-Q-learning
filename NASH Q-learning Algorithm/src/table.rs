use crate::core::{
    ActionIndex, GameSpec, JointActionIndex, NashQError, PlayerIndex, StateIndex,
    checked_joint_action_count,
};

/// Dense Q-table storage shape metadata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableShape {
    /// Number of players.
    pub num_players: usize,
    /// Number of states.
    pub num_states: usize,
    /// Number of joint actions (`J`).
    pub joint_action_count: usize,
    /// Total flat vector length (`num_players * num_states * joint_action_count`).
    pub len: usize,
}

/// Dense Q-tables with conceptual shape `[player][state][joint_action]`.
#[derive(Clone, Debug, PartialEq)]
pub struct QTables {
    spec: GameSpec,
    data: Vec<f64>,
}

impl QTables {
    /// Allocates zero-filled Q-tables.
    pub fn zeros(spec: &GameSpec) -> Result<Self, NashQError> {
        Self::filled(spec, 0.0)
    }

    /// Allocates Q-tables filled with a constant finite value.
    pub fn filled(spec: &GameSpec, value: f64) -> Result<Self, NashQError> {
        if !value.is_finite() {
            return Err(NashQError::NonFiniteFloat);
        }
        let shape = table_shape(spec)?;
        Ok(Self {
            spec: spec.clone(),
            data: vec![value; shape.len],
        })
    }

    /// Builds Q-tables from an owned vector, validating size and finiteness.
    pub fn from_vec(spec: &GameSpec, data: Vec<f64>) -> Result<Self, NashQError> {
        let shape = table_shape(spec)?;
        if data.len() != shape.len {
            return Err(NashQError::DimensionMismatch);
        }
        if data.iter().any(|x| !x.is_finite()) {
            return Err(NashQError::NonFiniteFloat);
        }
        Ok(Self {
            spec: spec.clone(),
            data,
        })
    }

    /// Returns the associated game specification.
    #[must_use]
    pub fn spec(&self) -> &GameSpec {
        &self.spec
    }

    /// Returns the dense table shape metadata.
    #[must_use]
    pub fn shape(&self) -> TableShape {
        // Safe to unwrap by construction invariants.
        table_shape(&self.spec).unwrap_or(TableShape {
            num_players: self.spec.num_players,
            num_states: self.spec.num_states,
            joint_action_count: 0,
            len: 0,
        })
    }

    /// Returns immutable raw flat storage.
    #[must_use]
    pub fn data(&self) -> &[f64] {
        &self.data
    }

    /// Convenience accessor for number of players.
    #[must_use]
    pub fn num_players(&self) -> usize {
        self.spec.num_players
    }

    /// Convenience accessor for number of states.
    #[must_use]
    pub fn num_states(&self) -> usize {
        self.spec.num_states
    }

    /// Convenience accessor for joint action count.
    #[must_use]
    pub fn joint_action_count(&self) -> usize {
        self.shape().joint_action_count
    }

    /// Returns one Q-value.
    pub fn get(
        &self,
        player: PlayerIndex,
        state: StateIndex,
        joint_action_index: JointActionIndex,
    ) -> Result<f64, NashQError> {
        let offset = flat_offset(&self.spec, player, state, joint_action_index)?;
        self.data
            .get(offset)
            .copied()
            .ok_or(NashQError::CounterOverflow)
    }

    /// Sets one Q-value.
    pub fn set(
        &mut self,
        player: PlayerIndex,
        state: StateIndex,
        joint_action_index: JointActionIndex,
        value: f64,
    ) -> Result<(), NashQError> {
        if !value.is_finite() {
            return Err(NashQError::NonFiniteFloat);
        }
        let offset = flat_offset(&self.spec, player, state, joint_action_index)?;
        let slot = self
            .data
            .get_mut(offset)
            .ok_or(NashQError::CounterOverflow)?;
        *slot = value;
        Ok(())
    }

    /// Returns immutable `[joint_action]` slice for one `(player, state)` block.
    pub fn player_state_slice(
        &self,
        player: PlayerIndex,
        state: StateIndex,
    ) -> Result<&[f64], NashQError> {
        let shape = self.shape();
        let start = flat_offset(&self.spec, player, state, 0)?;
        let end = start
            .checked_add(shape.joint_action_count)
            .ok_or(NashQError::CounterOverflow)?;
        self.data.get(start..end).ok_or(NashQError::CounterOverflow)
    }

    /// Returns mutable `[joint_action]` slice for one `(player, state)` block.
    pub fn player_state_slice_mut(
        &mut self,
        player: PlayerIndex,
        state: StateIndex,
    ) -> Result<&mut [f64], NashQError> {
        let shape = self.shape();
        let start = flat_offset(&self.spec, player, state, 0)?;
        let end = start
            .checked_add(shape.joint_action_count)
            .ok_or(NashQError::CounterOverflow)?;
        self.data
            .get_mut(start..end)
            .ok_or(NashQError::CounterOverflow)
    }

    /// Returns max norm distance between two Q-table tensors.
    pub fn max_abs_diff(&self, other: &Self) -> Result<f64, NashQError> {
        if self.shape() != other.shape() {
            return Err(NashQError::DimensionMismatch);
        }
        let mut max_diff = 0.0_f64;
        for (a, b) in self.data.iter().zip(other.data.iter()) {
            let d = (*a - *b).abs();
            if d > max_diff {
                max_diff = d;
            }
        }
        Ok(max_diff)
    }
}

/// Encodes a joint action into a flat index using little-endian mixed radix:
/// `idx = x0 + x1*a0 + x2*a0*a1 + ...`.
pub fn encode_joint_action(
    spec: &GameSpec,
    joint_action: &[ActionIndex],
) -> Result<JointActionIndex, NashQError> {
    if joint_action.len() != spec.num_players {
        return Err(NashQError::DimensionMismatch);
    }

    let mut index = 0_usize;
    let mut stride = 1_usize;
    for (k, &x_k) in joint_action.iter().enumerate() {
        let a_k = spec.action_counts[k];
        if x_k >= a_k {
            return Err(NashQError::JointActionOutOfBounds);
        }
        index = index
            .checked_add(x_k.checked_mul(stride).ok_or(NashQError::CounterOverflow)?)
            .ok_or(NashQError::CounterOverflow)?;
        stride = stride
            .checked_mul(a_k)
            .ok_or(NashQError::JointActionCountOverflow)?;
    }
    Ok(index)
}

/// Decodes a flat joint-action index into per-player actions (little-endian order).
pub fn decode_joint_action(
    spec: &GameSpec,
    index: JointActionIndex,
) -> Result<Vec<ActionIndex>, NashQError> {
    let joint_count = checked_joint_action_count(&spec.action_counts)?;
    if index >= joint_count {
        return Err(NashQError::JointActionOutOfBounds);
    }

    let mut rem = index;
    let mut out = vec![0_usize; spec.num_players];
    for (k, out_k) in out.iter_mut().enumerate() {
        let a_k = spec.action_counts[k];
        *out_k = rem % a_k;
        rem /= a_k;
    }
    Ok(out)
}

fn table_shape(spec: &GameSpec) -> Result<TableShape, NashQError> {
    let joint_action_count = checked_joint_action_count(&spec.action_counts)?;
    let len = spec
        .num_players
        .checked_mul(spec.num_states)
        .and_then(|x| x.checked_mul(joint_action_count))
        .ok_or(NashQError::CounterOverflow)?;
    Ok(TableShape {
        num_players: spec.num_players,
        num_states: spec.num_states,
        joint_action_count,
        len,
    })
}

fn flat_offset(
    spec: &GameSpec,
    player: PlayerIndex,
    state: StateIndex,
    joint_action_index: JointActionIndex,
) -> Result<usize, NashQError> {
    if player >= spec.num_players {
        return Err(NashQError::DimensionMismatch);
    }
    spec.validate_state(state)?;
    let j = checked_joint_action_count(&spec.action_counts)?;
    if joint_action_index >= j {
        return Err(NashQError::JointActionOutOfBounds);
    }

    let ps = player
        .checked_mul(spec.num_states)
        .and_then(|x| x.checked_add(state))
        .ok_or(NashQError::CounterOverflow)?;
    ps.checked_mul(j)
        .and_then(|x| x.checked_add(joint_action_index))
        .ok_or(NashQError::CounterOverflow)
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use proptest::prelude::*;

    fn spec_2p_2x3() -> GameSpec {
        GameSpec::new(2, 2, vec![2, 3], 0.9, 1e-10).expect("valid spec")
    }

    #[test]
    fn encode_decode_two_player_round_trip() {
        let spec = spec_2p_2x3();
        for a0 in 0..2 {
            for a1 in 0..3 {
                let ja = vec![a0, a1];
                let idx = encode_joint_action(&spec, &ja).expect("encode");
                let back = decode_joint_action(&spec, idx).expect("decode");
                assert_eq!(ja, back);
            }
        }
    }

    #[test]
    fn encoded_order_is_documented_little_endian() {
        let spec = spec_2p_2x3();
        // idx = x0 + x1*a0; with a0=2:
        // [0,0]->0, [1,0]->1, [0,1]->2, [1,1]->3, [0,2]->4, [1,2]->5
        assert_eq!(encode_joint_action(&spec, &[0, 0]).expect("encode"), 0);
        assert_eq!(encode_joint_action(&spec, &[1, 0]).expect("encode"), 1);
        assert_eq!(encode_joint_action(&spec, &[0, 1]).expect("encode"), 2);
        assert_eq!(encode_joint_action(&spec, &[1, 1]).expect("encode"), 3);
        assert_eq!(encode_joint_action(&spec, &[0, 2]).expect("encode"), 4);
        assert_eq!(encode_joint_action(&spec, &[1, 2]).expect("encode"), 5);
    }

    #[test]
    fn qtable_zeros_has_expected_shape() {
        let spec = spec_2p_2x3();
        let q = QTables::zeros(&spec).expect("zeros");
        let shape = q.shape();
        assert_eq!(shape.num_players, 2);
        assert_eq!(shape.num_states, 2);
        assert_eq!(shape.joint_action_count, 6);
        assert_eq!(shape.len, 24);
        assert_eq!(q.data().len(), 24);
        assert!(q.data().iter().all(|v| *v == 0.0));
    }

    #[test]
    fn qtable_get_set_hand_checked() {
        let spec = spec_2p_2x3();
        let mut q = QTables::zeros(&spec).expect("zeros");
        q.set(1, 0, 4, 3.25).expect("set");
        let v = q.get(1, 0, 4).expect("get");
        assert_abs_diff_eq!(v, 3.25, epsilon = 1e-12);
    }

    #[test]
    fn qtable_rejects_non_finite_set() {
        let spec = spec_2p_2x3();
        let mut q = QTables::zeros(&spec).expect("zeros");
        let err = q.set(0, 0, 0, f64::INFINITY).expect_err("must fail");
        assert_eq!(err, NashQError::NonFiniteFloat);
    }

    #[test]
    fn qtable_from_vec_rejects_wrong_len() {
        let spec = spec_2p_2x3();
        let err = QTables::from_vec(&spec, vec![0.0; 3]).expect_err("wrong len");
        assert_eq!(err, NashQError::DimensionMismatch);
    }

    #[test]
    fn player_state_slice_has_joint_action_count_len() {
        let spec = spec_2p_2x3();
        let q = QTables::zeros(&spec).expect("zeros");
        let slice = q.player_state_slice(1, 1).expect("slice");
        assert_eq!(slice.len(), 6);
    }

    #[test]
    fn max_abs_diff_hand_checked() {
        let spec = spec_2p_2x3();
        let mut a = QTables::zeros(&spec).expect("zeros");
        let mut b = QTables::zeros(&spec).expect("zeros");
        a.set(0, 0, 0, 1.0).expect("set");
        b.set(0, 0, 0, -2.5).expect("set");
        b.set(1, 1, 5, 1.0).expect("set");
        let d = a.max_abs_diff(&b).expect("diff");
        assert_abs_diff_eq!(d, 3.5, epsilon = 1e-12);
    }

    #[test]
    fn decode_rejects_index_equal_to_joint_count() {
        let spec = spec_2p_2x3();
        let err = decode_joint_action(&spec, 6).expect_err("must fail");
        assert_eq!(err, NashQError::JointActionOutOfBounds);
    }

    proptest! {
        #[test]
        fn prop_encode_decode_round_trip(
            a0 in 1usize..5,
            a1 in 1usize..5,
            x0 in 0usize..5,
            x1 in 0usize..5,
        ) {
            let spec = GameSpec::new(2, 1, vec![a0, a1], 0.9, 1e-10).expect("spec");
            let ja = vec![x0 % a0, x1 % a1];
            let idx = encode_joint_action(&spec, &ja).expect("encode");
            let back = decode_joint_action(&spec, idx).expect("decode");
            prop_assert_eq!(ja, back);
        }

        #[test]
        fn prop_norm_symmetry(v in proptest::collection::vec(-10.0f64..10.0f64, 12)) {
            let spec = GameSpec::new(1, 4, vec![3], 0.9, 1e-10).expect("spec");
            let a = QTables::from_vec(&spec, v.clone()).expect("from vec");
            let mut w = v;
            w.reverse();
            let b = QTables::from_vec(&spec, w).expect("from vec");
            let dab = a.max_abs_diff(&b).expect("diff");
            let dba = b.max_abs_diff(&a).expect("diff");
            prop_assert!((dab - dba).abs() <= 1e-12);
        }

        #[test]
        fn prop_self_distance_zero(v in proptest::collection::vec(-10.0f64..10.0f64, 12)) {
            let spec = GameSpec::new(1, 4, vec![3], 0.9, 1e-10).expect("spec");
            let a = QTables::from_vec(&spec, v).expect("from vec");
            let d = a.max_abs_diff(&a).expect("diff");
            prop_assert!(d.abs() <= 1e-12);
        }

        #[test]
        fn prop_finite_fill_invariant(value in -1_000.0f64..1_000.0f64) {
            let spec = GameSpec::new(3, 2, vec![2,2,2], 0.9, 1e-10).expect("spec");
            let q = QTables::filled(&spec, value).expect("filled");
            prop_assert!(q.data().iter().all(|x| x.is_finite()));
        }
    }
}
