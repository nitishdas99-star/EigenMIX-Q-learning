use nalgebra::{DMatrix, DVector};
use thiserror::Error;

pub type Result<T> = std::result::Result<T, EigenMixError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ModelDims {
    pub states: usize,
    pub actions: usize,
    pub components: usize,
    pub observations: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ActionMask {
    pub valid: Vec<Vec<bool>>,
}

impl ActionMask {
    pub fn new(valid: Vec<Vec<bool>>) -> Result<Self> {
        let mask = Self { valid };
        mask.validate()?;
        Ok(mask)
    }

    pub fn validate(&self) -> Result<()> {
        if self.valid.is_empty() {
            return Err(EigenMixError::InvalidActionMask);
        }
        let actions = self.valid[0].len();
        if actions == 0 {
            return Err(EigenMixError::InvalidActionMask);
        }

        for row in &self.valid {
            if row.len() != actions {
                return Err(EigenMixError::InvalidActionMask);
            }
            if !row.iter().any(|&ok| ok) {
                return Err(EigenMixError::InvalidActionMask);
            }
        }
        Ok(())
    }

    pub fn is_valid(&self, state: usize, action: usize) -> Result<bool> {
        if state >= self.states() || action >= self.actions() {
            return Err(EigenMixError::DimensionMismatch);
        }
        Ok(self.valid[state][action])
    }

    pub fn valid_actions(&self, state: usize) -> Result<impl Iterator<Item = usize> + '_> {
        let row = self
            .valid
            .get(state)
            .ok_or(EigenMixError::DimensionMismatch)?;
        Ok(row
            .iter()
            .enumerate()
            .filter_map(|(action, &ok)| ok.then_some(action)))
    }

    pub fn actions_for(&self, state: usize) -> Result<Vec<usize>> {
        Ok(self.valid_actions(state)?.collect())
    }

    pub fn states(&self) -> usize {
        self.valid.len()
    }

    pub fn actions(&self) -> usize {
        self.valid.first().map_or(0, Vec::len)
    }
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EigenMixConfig {
    pub alpha: f64,
    pub gamma: f64,
    pub beta: f64,
    pub lambda_reg: f64,
    pub lambda_pd: f64,
    pub step_penalty: f64,
    pub td_clip: f64,
    pub target_mix_prev: f64,
    pub epsilon_q: f64,
    pub epsilon_lambda: f64,
    pub constraint_c: f64,
    pub max_iterations: usize,
    pub components: usize,
    pub tolerance: f64,
}

impl Default for EigenMixConfig {
    fn default() -> Self {
        Self {
            alpha: 0.1,
            gamma: 0.95,
            beta: 0.9,
            lambda_reg: 0.01,
            lambda_pd: 1e-6,
            step_penalty: 0.0,
            td_clip: 0.0,
            target_mix_prev: 0.5,
            epsilon_q: 1e-8,
            epsilon_lambda: 1e-8,
            constraint_c: 1e9,
            max_iterations: 500,
            components: 1,
            tolerance: 1e-8,
        }
    }
}

impl EigenMixConfig {
    pub fn validate(&self) -> Result<()> {
        validate_config(self)
    }
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TmixParams {
    pub weights: DVector<f64>,
    pub mus: Vec<DVector<f64>>,
    pub sigmas: Vec<DMatrix<f64>>,
    pub nus: DVector<f64>,
}

impl TmixParams {
    pub fn validate(&self, p: usize) -> Result<()> {
        let g = self.weights.len();
        if g == 0 || self.mus.len() != g || self.sigmas.len() != g || self.nus.len() != g {
            return Err(EigenMixError::DimensionMismatch);
        }
        if self.weights.iter().any(|w| !w.is_finite() || *w <= 0.0) {
            return Err(EigenMixError::InvalidProbability);
        }
        if self.nus.iter().any(|nu| !nu.is_finite() || *nu <= 0.0) {
            return Err(EigenMixError::InvalidProbability);
        }
        let weight_sum: f64 = self.weights.iter().sum();
        if (weight_sum - 1.0).abs() > 1e-6 {
            return Err(EigenMixError::InvalidProbability);
        }
        for (mu, sigma) in self.mus.iter().zip(self.sigmas.iter()) {
            if mu.len() != p || sigma.nrows() != p || sigma.ncols() != p {
                return Err(EigenMixError::DimensionMismatch);
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct EigenCovariance {
    pub volume: f64,
    pub eigenvectors: DMatrix<f64>,
    pub normalized_eigenvalues: DVector<f64>,
    pub raw_eigenvalues: DVector<f64>,
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct TrainingReport {
    pub q: DMatrix<f64>,
    pub policy: Vec<usize>,
    pub iterations: usize,
    pub converged: bool,
    pub final_q_delta: f64,
    pub final_eigen_delta: f64,
    pub log_likelihood_history: Vec<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum EigenMixError {
    #[error("invalid configuration")]
    InvalidConfig,
    #[error("dimension mismatch")]
    DimensionMismatch,
    #[error("invalid action mask")]
    InvalidActionMask,
    #[error("non-finite input")]
    NonFiniteInput,
    #[error("matrix is not positive definite")]
    NonPositiveDefinite,
    #[error("matrix is singular")]
    SingularMatrix,
    #[error("invalid probability constraints")]
    InvalidProbability,
    #[error("state has an empty action set")]
    EmptyActionSet,
    #[error("failed to converge")]
    ConvergenceFailure,
}

pub fn validate_config(config: &EigenMixConfig) -> Result<()> {
    let alpha_ok = (0.0..=1.0).contains(&config.alpha) && config.alpha > 0.0;
    let gamma_ok = (0.0..1.0).contains(&config.gamma);
    let beta_ok = (0.0..1.0).contains(&config.beta);
    let lambda_ok = config.lambda_reg >= 0.0 && config.lambda_pd >= 0.0;
    let enhancement_ok = config.step_penalty >= 0.0
        && config.td_clip >= 0.0
        && (0.0..=1.0).contains(&config.target_mix_prev)
        && config.step_penalty.is_finite()
        && config.td_clip.is_finite()
        && config.target_mix_prev.is_finite();
    let tol_ok = config.epsilon_q > 0.0
        && config.epsilon_lambda > 0.0
        && config.constraint_c > 0.0
        && config.tolerance > 0.0;
    let sizes_ok = config.components > 0 && config.max_iterations > 0;

    if !(alpha_ok && gamma_ok && beta_ok && lambda_ok && enhancement_ok && tol_ok && sizes_ok) {
        return Err(EigenMixError::InvalidConfig);
    }
    Ok(())
}

pub fn validate_finite_matrix(name: &'static str, x: &DMatrix<f64>) -> Result<()> {
    let _ = name;
    if x.iter().any(|v| !v.is_finite()) {
        return Err(EigenMixError::NonFiniteInput);
    }
    Ok(())
}

pub fn validate_q_and_mask(q: &DMatrix<f64>, mask: &ActionMask) -> Result<ModelDims> {
    mask.validate()?;
    validate_finite_matrix("q", q)?;
    if q.nrows() != mask.states() || q.ncols() != mask.actions() {
        return Err(EigenMixError::DimensionMismatch);
    }

    Ok(ModelDims {
        states: q.nrows(),
        actions: q.ncols(),
        components: 0,
        observations: 0,
    })
}

pub fn validate_observations(observations: &DMatrix<f64>) -> Result<()> {
    if observations.nrows() == 0 || observations.ncols() == 0 {
        return Err(EigenMixError::DimensionMismatch);
    }
    validate_finite_matrix("observations", observations)
}

#[cfg(test)]
mod tests {
    use nalgebra::DMatrix;

    use super::{
        ActionMask, EigenMixConfig, EigenMixError, validate_config, validate_finite_matrix,
        validate_q_and_mask,
    };

    #[test]
    fn config_accepts_defaults() {
        let cfg = EigenMixConfig::default();
        assert_eq!(validate_config(&cfg), Ok(()));
    }

    #[test]
    fn config_rejects_gamma_one() {
        let cfg = EigenMixConfig {
            gamma: 1.0,
            ..EigenMixConfig::default()
        };
        assert_eq!(validate_config(&cfg), Err(EigenMixError::InvalidConfig));
    }

    #[test]
    fn config_rejects_negative_lambda() {
        let cfg = EigenMixConfig {
            lambda_reg: -1e-6,
            ..EigenMixConfig::default()
        };
        assert_eq!(validate_config(&cfg), Err(EigenMixError::InvalidConfig));
    }

    #[test]
    fn config_rejects_negative_step_penalty() {
        let cfg = EigenMixConfig {
            step_penalty: -1e-3,
            ..EigenMixConfig::default()
        };
        assert_eq!(validate_config(&cfg), Err(EigenMixError::InvalidConfig));
    }

    #[test]
    fn config_rejects_target_mix_out_of_range() {
        let cfg = EigenMixConfig {
            target_mix_prev: 1.1,
            ..EigenMixConfig::default()
        };
        assert_eq!(validate_config(&cfg), Err(EigenMixError::InvalidConfig));
    }

    #[test]
    fn mask_accepts_nonempty_rows() {
        let mask = ActionMask::new(vec![vec![true, false], vec![false, true]]);
        assert!(mask.is_ok());
    }

    #[test]
    fn mask_rejects_empty_state_actions() {
        let mask = ActionMask::new(vec![vec![true, false], vec![false, false]]);
        assert_eq!(mask, Err(EigenMixError::InvalidActionMask));
    }

    #[test]
    fn q_mask_dimension_mismatch() {
        let q = DMatrix::zeros(2, 3);
        let mask = ActionMask::new(vec![vec![true, false], vec![false, true]]).expect("mask");
        let result = validate_q_and_mask(&q, &mask);
        assert_eq!(result, Err(EigenMixError::DimensionMismatch));
    }

    #[test]
    fn finite_matrix_rejects_nan() {
        let x = DMatrix::from_row_slice(1, 2, &[0.0, f64::NAN]);
        assert_eq!(
            validate_finite_matrix("x", &x),
            Err(EigenMixError::NonFiniteInput)
        );
    }

    #[test]
    fn valid_actions_tie_order_is_index_order() {
        let mask = ActionMask::new(vec![vec![true, true]]).expect("mask");
        let actions: Vec<usize> = mask.valid_actions(0).expect("actions").collect();
        assert_eq!(actions, vec![0, 1]);
    }

    #[test]
    fn valid_mask_has_at_least_one_action_per_state_property_style() {
        let cases = [
            vec![vec![true]],
            vec![vec![true, false], vec![false, true]],
            vec![vec![true, true, false], vec![false, true, false]],
        ];
        for rows in cases {
            let mask = ActionMask::new(rows).expect("valid mask");
            for s in 0..mask.states() {
                assert!(mask.valid_actions(s).expect("actions").next().is_some());
            }
        }
    }

    #[test]
    fn accepted_configs_satisfy_bounds_property_style() {
        let cfg = EigenMixConfig::default();
        validate_config(&cfg).expect("valid config");
        assert!(cfg.alpha > 0.0 && cfg.alpha <= 1.0);
        assert!(cfg.gamma >= 0.0 && cfg.gamma < 1.0);
        assert!(cfg.beta >= 0.0 && cfg.beta < 1.0);
        assert!(cfg.lambda_reg >= 0.0);
        assert!(cfg.lambda_pd >= 0.0);
    }

    #[test]
    fn finite_matrices_without_nan_inf_pass_validation_property_style() {
        let x = DMatrix::from_row_slice(2, 2, &[0.0, 1.0, 2.0, 3.0]);
        assert!(validate_finite_matrix("x", &x).is_ok());
    }
}
