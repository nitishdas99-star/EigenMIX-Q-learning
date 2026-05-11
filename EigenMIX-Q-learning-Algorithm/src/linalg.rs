use nalgebra::{DMatrix, DVector, SymmetricEigen, linalg::Cholesky};

use crate::core::{EigenMixError, Result, validate_finite_matrix};

fn validate_tolerance(tol: f64) -> Result<()> {
    if !tol.is_finite() || tol < 0.0 {
        return Err(EigenMixError::InvalidConfig);
    }
    Ok(())
}

fn clamp_near_zero_negative(value: f64, tol: f64) -> Result<f64> {
    if !value.is_finite() {
        return Err(EigenMixError::NonFiniteInput);
    }
    if value >= 0.0 {
        return Ok(value);
    }
    let floor = tol.max(1e-12);
    if value.abs() <= floor {
        Ok(0.0)
    } else {
        Err(EigenMixError::NonPositiveDefinite)
    }
}

pub fn is_symmetric(a: &DMatrix<f64>, tol: f64) -> Result<bool> {
    validate_tolerance(tol)?;
    validate_finite_matrix("a", a)?;
    if a.nrows() != a.ncols() {
        return Ok(false);
    }
    for i in 0..a.nrows() {
        for j in (i + 1)..a.ncols() {
            if (a[(i, j)] - a[(j, i)]).abs() > tol {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

pub fn require_spd(a: &DMatrix<f64>, tol: f64) -> Result<()> {
    validate_tolerance(tol)?;
    validate_finite_matrix("a", a)?;
    if !is_symmetric(a, tol)? {
        return Err(EigenMixError::NonPositiveDefinite);
    }

    let chol = Cholesky::new(a.clone()).ok_or(EigenMixError::NonPositiveDefinite)?;
    let l = chol.l();
    for i in 0..l.nrows() {
        if l[(i, i)] <= tol {
            return Err(EigenMixError::NonPositiveDefinite);
        }
    }
    Ok(())
}

pub fn mahalanobis_squared(
    y: &DVector<f64>,
    mu: &DVector<f64>,
    sigma: &DMatrix<f64>,
    tol: f64,
) -> Result<f64> {
    validate_tolerance(tol)?;
    if y.len() != mu.len()
        || sigma.nrows() != sigma.ncols()
        || sigma.nrows() != y.len()
        || sigma.ncols() != y.len()
    {
        return Err(EigenMixError::DimensionMismatch);
    }
    if y.iter().any(|v| !v.is_finite()) || mu.iter().any(|v| !v.is_finite()) {
        return Err(EigenMixError::NonFiniteInput);
    }
    require_spd(sigma, tol)?;

    let delta = y - mu;
    let chol = Cholesky::new(sigma.clone()).ok_or(EigenMixError::NonPositiveDefinite)?;
    let solved = chol.solve(&delta);
    let raw = delta.dot(&solved);
    clamp_near_zero_negative(raw, tol)
}

pub fn frobenius_squared(q: &DMatrix<f64>) -> Result<f64> {
    validate_finite_matrix("q", q)?;
    Ok(q.iter().map(|v| v * v).sum())
}

pub fn trace_q_sigma_inv_qt(q: &DMatrix<f64>, sigma: &DMatrix<f64>, tol: f64) -> Result<f64> {
    validate_tolerance(tol)?;
    validate_finite_matrix("q", q)?;
    require_spd(sigma, tol)?;
    if q.nrows() != sigma.nrows() {
        return Err(EigenMixError::DimensionMismatch);
    }

    let chol = Cholesky::new(sigma.clone()).ok_or(EigenMixError::NonPositiveDefinite)?;
    let mut trace_value = 0.0;
    for col in 0..q.ncols() {
        let q_col = q.column(col).into_owned();
        let solved = chol.solve(&q_col);
        trace_value += clamp_near_zero_negative(q_col.dot(&solved), tol)?;
    }
    if !trace_value.is_finite() {
        return Err(EigenMixError::NonFiniteInput);
    }
    Ok(trace_value)
}

pub fn solve_spd_matrix_right_regularizer(
    q: &DMatrix<f64>,
    sigma: &DMatrix<f64>,
    lambda_reg: f64,
    tol: f64,
) -> Result<DMatrix<f64>> {
    validate_tolerance(tol)?;
    validate_finite_matrix("q", q)?;
    if !lambda_reg.is_finite() || lambda_reg < 0.0 {
        return Err(EigenMixError::InvalidConfig);
    }
    require_spd(sigma, tol)?;
    if q.ncols() != sigma.nrows() {
        return Err(EigenMixError::DimensionMismatch);
    }
    if lambda_reg == 0.0 {
        return Ok(q.clone());
    }

    let p = sigma.nrows();
    let mut sigma_plus = sigma.clone();
    for i in 0..p {
        sigma_plus[(i, i)] += lambda_reg;
    }
    require_spd(&sigma_plus, tol)?;
    let chol = Cholesky::new(sigma_plus).ok_or(EigenMixError::NonPositiveDefinite)?;

    // Computes (Sigma + lambda I)^-1 Sigma, equivalent to (I + lambda Sigma^-1)^-1.
    let mut right_factor = sigma.clone();
    chol.solve_mut(&mut right_factor);
    Ok(q * right_factor)
}

pub(crate) fn log_det_spd(a: &DMatrix<f64>, tol: f64) -> Result<f64> {
    require_spd(a, tol)?;
    let chol = Cholesky::new(a.clone()).ok_or(EigenMixError::NonPositiveDefinite)?;
    let l = chol.l();
    let mut acc = 0.0;
    for i in 0..l.nrows() {
        acc += l[(i, i)].ln();
    }
    Ok(2.0 * acc)
}

pub fn condition_number_spd(a: &DMatrix<f64>, tol: f64) -> Result<f64> {
    require_spd(a, tol)?;
    let eig = SymmetricEigen::new(a.clone());
    let mut min_eig = f64::INFINITY;
    let mut max_eig = 0.0_f64;
    for &value in eig.eigenvalues.iter() {
        min_eig = min_eig.min(value);
        max_eig = max_eig.max(value);
    }
    if min_eig <= tol {
        return Err(EigenMixError::NonPositiveDefinite);
    }
    Ok(max_eig / min_eig)
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use nalgebra::{DMatrix, DVector};

    use super::{
        frobenius_squared, is_symmetric, mahalanobis_squared, require_spd,
        solve_spd_matrix_right_regularizer, trace_q_sigma_inv_qt,
    };
    use crate::core::EigenMixError;

    #[test]
    fn identity_is_spd() {
        let a = DMatrix::identity(3, 3);
        assert!(require_spd(&a, 1e-12).is_ok());
    }

    #[test]
    fn singular_matrix_not_spd() {
        let a = DMatrix::from_row_slice(2, 2, &[1.0, 1.0, 1.0, 1.0]);
        assert_eq!(
            require_spd(&a, 1e-12),
            Err(EigenMixError::NonPositiveDefinite)
        );
    }

    #[test]
    fn nonsymmetric_rejected() {
        let a = DMatrix::from_row_slice(2, 2, &[1.0, 2.0, 3.0, 1.0]);
        assert_eq!(is_symmetric(&a, 1e-12), Ok(false));
        assert_eq!(
            require_spd(&a, 1e-12),
            Err(EigenMixError::NonPositiveDefinite)
        );
    }

    #[test]
    fn mahalanobis_identity_hand_check() {
        let y = DVector::from_vec(vec![3.0, 4.0]);
        let mu = DVector::zeros(2);
        let sigma = DMatrix::identity(2, 2);
        let delta = mahalanobis_squared(&y, &mu, &sigma, 1e-12).expect("delta");
        assert_abs_diff_eq!(delta, 25.0, epsilon = 1e-12);
    }

    #[test]
    fn frobenius_hand_check() {
        let q = DMatrix::from_row_slice(2, 2, &[1.0, 2.0, 3.0, 4.0]);
        let f2 = frobenius_squared(&q).expect("frobenius");
        assert_abs_diff_eq!(f2, 30.0, epsilon = 1e-12);
    }

    #[test]
    fn trace_penalty_identity() {
        let q = DMatrix::from_row_slice(2, 2, &[1.0, 2.0, 3.0, 4.0]);
        let sigma = DMatrix::identity(2, 2);
        let value = trace_q_sigma_inv_qt(&q, &sigma, 1e-12).expect("trace");
        assert_abs_diff_eq!(value, 30.0, epsilon = 1e-12);
    }

    #[test]
    fn dimension_mismatch_mahalanobis() {
        let y = DVector::from_vec(vec![1.0, 2.0, 3.0]);
        let mu = DVector::from_vec(vec![1.0, 2.0]);
        let sigma = DMatrix::identity(2, 2);
        let result = mahalanobis_squared(&y, &mu, &sigma, 1e-12);
        assert_eq!(result, Err(EigenMixError::DimensionMismatch));
    }

    #[test]
    fn near_zero_negative_delta_clamped() {
        let y = DVector::from_vec(vec![1e-16, 0.0]);
        let mu = DVector::zeros(2);
        let sigma = DMatrix::identity(2, 2);
        let delta = mahalanobis_squared(&y, &mu, &sigma, 1e-12).expect("delta");
        assert!(delta >= 0.0);
    }

    #[test]
    fn right_regularizer_lambda_zero_identity() {
        let q = DMatrix::from_row_slice(2, 2, &[1.0, 2.0, 3.0, 4.0]);
        let sigma = DMatrix::identity(2, 2);
        let out = solve_spd_matrix_right_regularizer(&q, &sigma, 0.0, 1e-12).expect("regularizer");
        assert_abs_diff_eq!(out[(0, 0)], 1.0, epsilon = 1e-12);
        assert_abs_diff_eq!(out[(0, 1)], 2.0, epsilon = 1e-12);
        assert_abs_diff_eq!(out[(1, 0)], 3.0, epsilon = 1e-12);
        assert_abs_diff_eq!(out[(1, 1)], 4.0, epsilon = 1e-12);
    }
}
