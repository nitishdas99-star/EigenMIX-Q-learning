use nalgebra::{DMatrix, linalg::Cholesky};

use crate::core::{EigenMixError, Result};
use crate::eigen::condition_number;
use crate::linalg::{frobenius_squared, require_spd, trace_q_sigma_inv_qt};

#[derive(Debug, Clone, Copy)]
pub struct ConstraintReport {
    pub frobenius_squared: f64,
    pub trace_penalty: f64,
    pub satisfies_lower: bool,
    pub satisfies_upper: bool,
}

fn trace_term(q: &DMatrix<f64>, sigma: &DMatrix<f64>, tol: f64) -> Result<f64> {
    if q.nrows() == sigma.nrows() {
        trace_q_sigma_inv_qt(q, sigma, tol)
    } else if q.ncols() == sigma.nrows() {
        trace_q_sigma_inv_qt(&q.transpose().into_owned(), sigma, tol)
    } else {
        Err(EigenMixError::DimensionMismatch)
    }
}

pub fn q_discrepancy_objective(q: &DMatrix<f64>, q_t: &DMatrix<f64>) -> Result<f64> {
    if q.shape() != q_t.shape() {
        return Err(EigenMixError::DimensionMismatch);
    }
    let diff = q - q_t;
    frobenius_squared(&diff)
}

pub fn regularized_q_objective(
    q: &DMatrix<f64>,
    q_t: &DMatrix<f64>,
    sigma: &DMatrix<f64>,
    lambda_reg: f64,
    tol: f64,
) -> Result<f64> {
    if !lambda_reg.is_finite() || lambda_reg < 0.0 {
        return Err(EigenMixError::InvalidConfig);
    }
    let discrepancy = q_discrepancy_objective(q, q_t)?;
    let trace = trace_term(q, sigma, tol)?;
    Ok(discrepancy + lambda_reg * trace)
}

pub fn condition_penalty(sigmas: &[DMatrix<f64>], lambda_reg: f64, tol: f64) -> Result<f64> {
    if !lambda_reg.is_finite() || lambda_reg < 0.0 || !tol.is_finite() || tol <= 0.0 {
        return Err(EigenMixError::InvalidConfig);
    }
    if sigmas.is_empty() {
        return Err(EigenMixError::DimensionMismatch);
    }

    let mut penalty = 0.0;
    for sigma in sigmas {
        let kappa = condition_number(sigma, tol)?;
        let delta = kappa - 1.0;
        penalty += delta * delta;
    }
    Ok(lambda_reg * penalty)
}

pub fn check_q_constraints(
    q: &DMatrix<f64>,
    sigma: &DMatrix<f64>,
    c: f64,
    tol: f64,
) -> Result<ConstraintReport> {
    if !c.is_finite() || c <= 0.0 {
        return Err(EigenMixError::InvalidConfig);
    }
    let fro_sq = frobenius_squared(q)?;
    let trace = trace_term(q, sigma, tol)?;
    Ok(ConstraintReport {
        frobenius_squared: fro_sq,
        trace_penalty: trace,
        satisfies_lower: fro_sq <= trace + tol,
        satisfies_upper: trace <= c + tol,
    })
}

pub fn regularized_q_solution(
    q_t: &DMatrix<f64>,
    sigma: &DMatrix<f64>,
    lambda_reg: f64,
    tol: f64,
) -> Result<DMatrix<f64>> {
    if !lambda_reg.is_finite() || lambda_reg < 0.0 {
        return Err(EigenMixError::InvalidConfig);
    }
    require_spd(sigma, tol)?;
    if lambda_reg == 0.0 {
        return Ok(q_t.clone());
    }

    // Primary form: (Sigma + lambda I) X = Sigma Q_t, for X = Q_reg.
    if q_t.nrows() == sigma.nrows() {
        let p = sigma.nrows();
        let mut lhs = sigma.clone();
        for i in 0..p {
            lhs[(i, i)] += lambda_reg;
        }
        require_spd(&lhs, tol)?;
        let chol = Cholesky::new(lhs).ok_or(EigenMixError::NonPositiveDefinite)?;

        let rhs = sigma * q_t;
        let mut x = rhs.clone();
        chol.solve_mut(&mut x);
        return Ok(x);
    }

    // Secondary compatibility form (right-sided regularization on transposed system).
    if q_t.ncols() == sigma.nrows() {
        let solved = regularized_q_solution(&q_t.transpose().into_owned(), sigma, lambda_reg, tol)?;
        return Ok(solved.transpose().into_owned());
    }

    Err(EigenMixError::DimensionMismatch)
}

// Compatibility wrappers for earlier steps/modules.
pub fn regularization_penalty(
    q: &DMatrix<f64>,
    covariance: &DMatrix<f64>,
    lambda_reg: f64,
    tolerance: f64,
) -> Result<f64> {
    if !lambda_reg.is_finite() || lambda_reg < 0.0 {
        return Err(EigenMixError::InvalidConfig);
    }
    Ok(lambda_reg * trace_term(q, covariance, tolerance)?)
}

pub fn regularized_q_update(
    q_t: &DMatrix<f64>,
    covariance: &DMatrix<f64>,
    lambda_reg: f64,
    tolerance: f64,
) -> Result<DMatrix<f64>> {
    regularized_q_solution(q_t, covariance, lambda_reg, tolerance)
}

pub fn objective_and_constraint_status(
    q_next: &DMatrix<f64>,
    q_prev: &DMatrix<f64>,
    covariance: &DMatrix<f64>,
    lambda_reg: f64,
    bound_c: f64,
    tolerance: f64,
) -> Result<(f64, f64, bool)> {
    let objective = regularized_q_objective(q_next, q_prev, covariance, lambda_reg, tolerance)?;
    let report = check_q_constraints(q_next, covariance, bound_c, tolerance)?;
    Ok((
        objective,
        report.trace_penalty,
        report.satisfies_lower && report.satisfies_upper,
    ))
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use nalgebra::DMatrix;

    use super::{
        check_q_constraints, condition_penalty, q_discrepancy_objective, regularized_q_objective,
        regularized_q_solution,
    };

    #[test]
    fn discrepancy_zero_for_equal_q() {
        let q = DMatrix::from_row_slice(2, 2, &[1.0, 2.0, 3.0, 4.0]);
        let v = q_discrepancy_objective(&q, &q).expect("discrepancy");
        assert_abs_diff_eq!(v, 0.0, epsilon = 1e-12);
    }

    #[test]
    fn regularized_objective_is_positive() {
        let q = DMatrix::from_row_slice(2, 2, &[1.0, 2.0, 3.0, 4.0]);
        let q_t = DMatrix::zeros(2, 2);
        let sigma = DMatrix::identity(2, 2);
        let v = regularized_q_objective(&q, &q_t, &sigma, 0.1, 1e-10).expect("objective");
        assert!(v > 0.0);
    }

    #[test]
    fn condition_penalty_identity_is_zero() {
        let sigmas = vec![DMatrix::identity(2, 2), DMatrix::identity(3, 3)];
        let p = condition_penalty(&sigmas, 0.5, 1e-10).expect("penalty");
        assert_abs_diff_eq!(p, 0.0, epsilon = 1e-12);
    }

    #[test]
    fn constraints_report_flags() {
        let q = DMatrix::from_row_slice(2, 1, &[1.0, 0.0]);
        let sigma = DMatrix::identity(2, 2);
        let r = check_q_constraints(&q, &sigma, 10.0, 1e-10).expect("constraints");
        assert!(r.satisfies_upper);
    }

    #[test]
    fn regularized_solution_shrinks_with_identity_sigma() {
        let q = DMatrix::from_row_slice(2, 2, &[2.0, 0.0, 0.0, 1.0]);
        let sigma = DMatrix::identity(2, 2);
        let out = regularized_q_solution(&q, &sigma, 0.5, 1e-10).expect("solution");
        assert!(out.norm_squared() <= q.norm_squared() + 1e-12);
    }
}
