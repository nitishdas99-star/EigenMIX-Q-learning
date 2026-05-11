use crate::core_types::{
    validate_action, validate_state, ActionId, ActionLayout, HetUpError, StateId,
};

/// Ragged tabular Q-value storage.
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[derive(Debug, Clone, PartialEq)]
pub struct QTable {
    layout: ActionLayout,
    values: Vec<Vec<f64>>,
}

impl QTable {
    /// Create a zero-initialized Q-table.
    pub fn zeros(layout: ActionLayout) -> Result<Self, HetUpError> {
        layout.validate()?;
        let values = layout
            .actions_per_state
            .iter()
            .map(|&n_actions| vec![0.0; n_actions])
            .collect::<Vec<_>>();
        Ok(Self { layout, values })
    }

    /// Create a constant-initialized Q-table.
    pub fn filled(layout: ActionLayout, value: f64) -> Result<Self, HetUpError> {
        if !value.is_finite() {
            return Err(HetUpError::InvalidFloat);
        }
        layout.validate()?;
        let values = layout
            .actions_per_state
            .iter()
            .map(|&n_actions| vec![value; n_actions])
            .collect::<Vec<_>>();
        Ok(Self { layout, values })
    }

    /// Build Q-table from explicit values with shape validation.
    pub fn from_values(layout: ActionLayout, values: Vec<Vec<f64>>) -> Result<Self, HetUpError> {
        layout.validate()?;
        if values.len() != layout.n_states() {
            return Err(HetUpError::DimensionMismatch);
        }
        for (state, row) in values.iter().enumerate() {
            if row.len() != layout.actions_per_state[state] {
                return Err(HetUpError::DimensionMismatch);
            }
            if row.iter().any(|value| !value.is_finite()) {
                return Err(HetUpError::InvalidFloat);
            }
        }
        Ok(Self { layout, values })
    }

    /// Borrow layout.
    pub fn layout(&self) -> &ActionLayout {
        &self.layout
    }

    /// Number of states.
    pub fn n_states(&self) -> usize {
        self.layout.n_states()
    }

    /// Number of actions for a state.
    pub fn n_actions(&self, state: StateId) -> Result<usize, HetUpError> {
        validate_state(&self.layout, state)?;
        Ok(self.layout.actions_per_state[state])
    }

    /// Get one Q-value.
    pub fn get(&self, state: StateId, action: ActionId) -> Result<f64, HetUpError> {
        validate_action(&self.layout, state, action)?;
        Ok(self.values[state][action])
    }

    /// Set one Q-value.
    pub fn set(&mut self, state: StateId, action: ActionId, value: f64) -> Result<(), HetUpError> {
        if !value.is_finite() {
            return Err(HetUpError::InvalidFloat);
        }
        validate_action(&self.layout, state, action)?;
        self.values[state][action] = value;
        Ok(())
    }

    /// Borrow one state row.
    pub fn row(&self, state: StateId) -> Result<&[f64], HetUpError> {
        validate_state(&self.layout, state)?;
        Ok(&self.values[state])
    }

    /// Borrow one state row mutably.
    pub fn row_mut(&mut self, state: StateId) -> Result<&mut [f64], HetUpError> {
        validate_state(&self.layout, state)?;
        Ok(&mut self.values[state])
    }

    /// Average one `(state, action)` Q-value from two compatible tables.
    pub fn average_value(
        q1: &QTable,
        q2: &QTable,
        state: StateId,
        action: ActionId,
    ) -> Result<f64, HetUpError> {
        ensure_compatible(q1, q2)?;
        let v1 = q1.get(state, action)?;
        let v2 = q2.get(state, action)?;
        Ok(0.5 * v1 + 0.5 * v2)
    }

    /// Average one state row from two compatible tables.
    pub fn average_row(q1: &QTable, q2: &QTable, state: StateId) -> Result<Vec<f64>, HetUpError> {
        ensure_compatible(q1, q2)?;
        let row1 = q1.row(state)?;
        let row2 = q2.row(state)?;
        Ok(row1
            .iter()
            .zip(row2.iter())
            .map(|(v1, v2)| 0.5 * v1 + 0.5 * v2)
            .collect())
    }
}

/// Ensure two Q-tables have identical state/action layouts.
pub fn ensure_compatible(q1: &QTable, q2: &QTable) -> Result<(), HetUpError> {
    if q1.layout != q2.layout {
        return Err(HetUpError::DimensionMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use approx::{assert_abs_diff_eq, assert_relative_eq};
    use proptest::prelude::*;

    use super::*;

    fn layout() -> ActionLayout {
        ActionLayout {
            actions_per_state: vec![2, 3],
        }
    }

    #[test]
    fn zero_table_hand_checkable() {
        let table = QTable::zeros(layout()).expect("zeros must build");
        assert_eq!(table.get(0, 0).expect("read q[0][0]"), 0.0);
        assert_eq!(table.get(1, 2).expect("read q[1][2]"), 0.0);
    }

    #[test]
    fn filled_table_values() {
        let table = QTable::filled(layout(), 2.5).expect("filled table");
        assert_eq!(table.get(0, 0).expect("read q[0][0]"), 2.5);
        assert_eq!(table.get(0, 1).expect("read q[0][1]"), 2.5);
        assert_eq!(table.get(1, 0).expect("read q[1][0]"), 2.5);
        assert_eq!(table.get(1, 2).expect("read q[1][2]"), 2.5);
    }

    #[test]
    fn set_and_get_round_trip() {
        let mut table = QTable::zeros(layout()).expect("zeros must build");
        table.set(1, 1, 7.5).expect("set value");
        assert_eq!(table.get(1, 1).expect("read value"), 7.5);
    }

    #[test]
    fn invalid_state_errors() {
        let table = QTable::zeros(layout()).expect("zeros must build");
        assert!(matches!(table.n_actions(99), Err(HetUpError::InvalidState)));
        assert!(matches!(table.row(99), Err(HetUpError::InvalidState)));
        assert!(matches!(table.get(99, 0), Err(HetUpError::InvalidState)));
    }

    #[test]
    fn dimension_mismatch_from_values_errors() {
        let bad_shape_rows = vec![vec![1.0, 2.0]];
        assert!(matches!(
            QTable::from_values(layout(), bad_shape_rows),
            Err(HetUpError::DimensionMismatch)
        ));

        let bad_shape_cols = vec![vec![1.0], vec![2.0, 3.0, 4.0]];
        assert!(matches!(
            QTable::from_values(layout(), bad_shape_cols),
            Err(HetUpError::DimensionMismatch)
        ));
    }

    #[test]
    fn average_value_hand_checkable() {
        let q1 =
            QTable::from_values(layout(), vec![vec![2.0, 4.0], vec![6.0, 8.0, 10.0]]).expect("q1");
        let q2 =
            QTable::from_values(layout(), vec![vec![6.0, 2.0], vec![2.0, 6.0, 14.0]]).expect("q2");
        let avg = QTable::average_value(&q1, &q2, 1, 2).expect("average value");
        assert_abs_diff_eq!(avg, 12.0, epsilon = 1e-12);
    }

    #[test]
    fn average_row_ragged_state() {
        let q1 =
            QTable::from_values(layout(), vec![vec![1.0, 3.0], vec![2.0, 4.0, 6.0]]).expect("q1");
        let q2 =
            QTable::from_values(layout(), vec![vec![5.0, 7.0], vec![8.0, 10.0, 12.0]]).expect("q2");
        let avg = QTable::average_row(&q1, &q2, 1).expect("average row");
        assert_eq!(avg, vec![5.0, 7.0, 9.0]);
    }

    #[test]
    fn reject_nonfinite_set() {
        let mut table = QTable::zeros(layout()).expect("zeros must build");
        assert!(matches!(
            table.set(0, 0, f64::INFINITY),
            Err(HetUpError::InvalidFloat)
        ));
        assert!(matches!(
            table.set(0, 1, f64::NAN),
            Err(HetUpError::InvalidFloat)
        ));
    }

    #[test]
    fn numeric_stability_large_average() {
        let large = 1.0e308;
        let q1 = QTable::from_values(
            layout(),
            vec![vec![large, large], vec![large, large, large]],
        )
        .expect("q1");
        let q2 = QTable::from_values(
            layout(),
            vec![vec![large, large], vec![large, large, large]],
        )
        .expect("q2");
        let avg = QTable::average_value(&q1, &q2, 0, 0).expect("large avg");
        assert!(avg.is_finite());
        assert_relative_eq!(avg, large, max_relative = 1e-12);
    }

    proptest! {
        #[test]
        fn average_row_elementwise_property(
            a0 in -1.0e6f64..1.0e6,
            a1 in -1.0e6f64..1.0e6,
            b0 in -1.0e6f64..1.0e6,
            b1 in -1.0e6f64..1.0e6,
        ) {
            let prop_layout = ActionLayout {
                actions_per_state: vec![2],
            };
            let q1 = QTable::from_values(prop_layout.clone(), vec![vec![a0, a1]]).expect("q1");
            let q2 = QTable::from_values(prop_layout, vec![vec![b0, b1]]).expect("q2");
            let row = QTable::average_row(&q1, &q2, 0).expect("row avg");
            prop_assert_eq!(row.len(), 2);
            prop_assert!((row[0] - (0.5 * a0 + 0.5 * b0)).abs() <= 1e-9);
            prop_assert!((row[1] - (0.5 * a1 + 0.5 * b1)).abs() <= 1e-9);
        }
    }
}
