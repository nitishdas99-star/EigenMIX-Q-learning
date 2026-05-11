use nalgebra::{DMatrix, DVector, SymmetricEigen};

use crate::core::{EigenCovariance, EigenMixError, Result};
use crate::linalg::{log_det_spd, require_spd};

pub fn decompose_covariance(covariance: &DMatrix<f64>, tolerance: f64) -> Result<EigenCovariance> {
    require_spd(covariance, tolerance)?;
    let p = covariance.nrows();

    let eig = SymmetricEigen::new(covariance.clone());
    let mut pairs: Vec<(f64, DVector<f64>)> = (0..p)
        .map(|idx| {
            (
                eig.eigenvalues[idx],
                eig.eigenvectors.column(idx).into_owned(),
            )
        })
        .collect();
    pairs.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    let raw = DVector::from_iterator(p, pairs.iter().map(|(v, _)| *v));
    if raw.iter().any(|v| *v <= tolerance || !v.is_finite()) {
        return Err(EigenMixError::NonPositiveDefinite);
    }

    let mut eigenvectors = DMatrix::zeros(p, p);
    for (col, (_, vec)) in pairs.iter().enumerate() {
        for row in 0..p {
            eigenvectors[(row, col)] = vec[row];
        }
    }

    let log_volume = raw.iter().map(|v| v.ln()).sum::<f64>() / (p as f64);
    let volume = log_volume.exp();
    let normalized = raw.map(|v| v / volume);

    Ok(EigenCovariance {
        volume,
        eigenvectors,
        normalized_eigenvalues: normalized,
        raw_eigenvalues: raw,
    })
}

pub fn reconstruct_covariance(e: &EigenCovariance) -> Result<DMatrix<f64>> {
    let p = e.raw_eigenvalues.len();
    if p == 0
        || e.eigenvectors.nrows() != p
        || e.eigenvectors.ncols() != p
        || e.normalized_eigenvalues.len() != p
    {
        return Err(EigenMixError::DimensionMismatch);
    }
    if !e.volume.is_finite() || e.volume <= 0.0 {
        return Err(EigenMixError::NonPositiveDefinite);
    }
    if e.raw_eigenvalues
        .iter()
        .any(|v| !v.is_finite() || *v <= 0.0)
        || e.normalized_eigenvalues
            .iter()
            .any(|v| !v.is_finite() || *v <= 0.0)
    {
        return Err(EigenMixError::NonPositiveDefinite);
    }

    let diag = DMatrix::from_diagonal(&e.normalized_eigenvalues);
    let recon = e.volume * (&e.eigenvectors * diag * e.eigenvectors.transpose());
    Ok(0.5 * (&recon + recon.transpose()))
}

pub fn condition_number_from_eigen(e: &EigenCovariance) -> Result<f64> {
    if e.raw_eigenvalues.is_empty() {
        return Err(EigenMixError::DimensionMismatch);
    }
    let mut min_eig = f64::INFINITY;
    let mut max_eig = f64::NEG_INFINITY;
    for &value in e.raw_eigenvalues.iter() {
        if !value.is_finite() || value <= 0.0 {
            return Err(EigenMixError::NonPositiveDefinite);
        }
        min_eig = min_eig.min(value);
        max_eig = max_eig.max(value);
    }
    if min_eig <= 0.0 {
        return Err(EigenMixError::NonPositiveDefinite);
    }
    Ok(max_eig / min_eig)
}

pub fn condition_number(sigma: &DMatrix<f64>, tol: f64) -> Result<f64> {
    let e = decompose_covariance(sigma, tol)?;
    condition_number_from_eigen(&e)
}

pub fn log_diagonalization_objective(
    d: &DMatrix<f64>,
    matrices: &[DMatrix<f64>],
    weights: &[f64],
    tol: f64,
) -> Result<f64> {
    if matrices.is_empty() || matrices.len() != weights.len() {
        return Err(EigenMixError::DimensionMismatch);
    }
    if d.nrows() == 0 || d.nrows() != d.ncols() {
        return Err(EigenMixError::DimensionMismatch);
    }
    if !tol.is_finite() || tol <= 0.0 {
        return Err(EigenMixError::InvalidConfig);
    }
    if d.iter().any(|v| !v.is_finite()) || weights.iter().any(|w| !w.is_finite() || *w < 0.0) {
        return Err(EigenMixError::NonFiniteInput);
    }

    let orthogonality = d.transpose() * d - DMatrix::identity(d.nrows(), d.ncols());
    let max_abs = orthogonality
        .iter()
        .fold(0.0_f64, |acc, v| acc.max(v.abs()));
    if max_abs > tol {
        return Err(EigenMixError::InvalidConfig);
    }

    let mut objective = 0.0;
    for (matrix, &weight) in matrices.iter().zip(weights.iter()) {
        if matrix.nrows() != d.nrows() || matrix.ncols() != d.ncols() {
            return Err(EigenMixError::DimensionMismatch);
        }
        require_spd(matrix, tol)?;
        let b = d.transpose() * matrix * d;
        require_spd(&b, tol)?;

        let mut log_diag_sum = 0.0;
        for i in 0..b.nrows() {
            let diag = b[(i, i)];
            if diag <= tol {
                return Err(EigenMixError::NonPositiveDefinite);
            }
            log_diag_sum += diag.ln();
        }
        let log_det = log_det_spd(&b, tol)?;
        objective += weight * (log_diag_sum - log_det);
    }

    if !objective.is_finite() {
        return Err(EigenMixError::NonFiniteInput);
    }
    Ok(objective)
}

pub fn decompose_all(covariances: &[DMatrix<f64>], tolerance: f64) -> Result<Vec<EigenCovariance>> {
    covariances
        .iter()
        .map(|sigma| decompose_covariance(sigma, tolerance))
        .collect()
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use nalgebra::{DMatrix, DVector};

    use super::{
        EigenCovariance, condition_number, condition_number_from_eigen, decompose_covariance,
        log_diagonalization_objective, reconstruct_covariance,
    };

    #[test]
    fn decompose_and_reconstruct_matches_input() {
        let sigma = DMatrix::from_row_slice(2, 2, &[4.0, 1.0, 1.0, 3.0]);
        let e = decompose_covariance(&sigma, 1e-10).expect("decompose");
        let recon = reconstruct_covariance(&e).expect("reconstruct");
        for r in 0..2 {
            for c in 0..2 {
                assert_abs_diff_eq!(recon[(r, c)], sigma[(r, c)], epsilon = 1e-8);
            }
        }
        let prod_norm: f64 = e.normalized_eigenvalues.iter().product();
        assert_abs_diff_eq!(prod_norm, 1.0, epsilon = 1e-8);
    }

    #[test]
    fn condition_number_matches_hand_result() {
        let e = EigenCovariance {
            volume: 1.0,
            eigenvectors: DMatrix::identity(2, 2),
            normalized_eigenvalues: DVector::from_vec(vec![4.0, 1.0]),
            raw_eigenvalues: DVector::from_vec(vec![4.0, 1.0]),
        };
        let k = condition_number_from_eigen(&e).expect("kappa");
        assert_abs_diff_eq!(k, 4.0, epsilon = 1e-12);
    }

    #[test]
    fn condition_number_from_sigma_is_positive() {
        let sigma = DMatrix::from_row_slice(2, 2, &[4.0, 1.0, 1.0, 3.0]);
        let k = condition_number(&sigma, 1e-10).expect("kappa");
        assert!(k >= 1.0);
    }

    #[test]
    fn diagonalization_objective_identity_d_is_zero_for_diagonal() {
        let d = DMatrix::identity(2, 2);
        let matrices = vec![
            DMatrix::from_diagonal(&DVector::from_vec(vec![2.0, 1.0])),
            DMatrix::from_diagonal(&DVector::from_vec(vec![3.0, 0.5])),
        ];
        let weights = vec![1.0, 2.0];
        let value =
            log_diagonalization_objective(&d, &matrices, &weights, 1e-10).expect("objective");
        assert_abs_diff_eq!(value, 0.0, epsilon = 1e-10);
    }
}
