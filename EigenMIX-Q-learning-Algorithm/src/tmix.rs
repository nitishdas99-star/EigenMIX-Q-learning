use nalgebra::{DMatrix, DVector};
use statrs::function::gamma::ln_gamma;

use crate::core::{EigenMixError, Result, TmixParams, validate_finite_matrix};
use crate::linalg::{log_det_spd, mahalanobis_squared, require_spd};

const INTERNAL_TOL: f64 = 1e-10;

#[derive(Debug, Clone)]
pub struct TmixEstep {
    pub responsibilities: DMatrix<f64>, // g x n
    pub tau: DMatrix<f64>,              // g x n
    pub log_likelihood: f64,
}

fn log_sum_exp(values: &[f64]) -> f64 {
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let sum: f64 = values.iter().map(|v| (*v - max).exp()).sum();
    max + sum.ln()
}

fn log_multivariate_t_pdf_from_delta(
    delta: f64,
    sigma: &DMatrix<f64>,
    nu: f64,
    p: usize,
    tol: f64,
) -> Result<f64> {
    if nu <= 0.0 || !nu.is_finite() || !delta.is_finite() || delta < 0.0 {
        return Err(EigenMixError::InvalidConfig);
    }
    let log_det = log_det_spd(sigma, tol)?;
    let p_f = p as f64;

    let norm = ln_gamma((nu + p_f) * 0.5)
        - ln_gamma(nu * 0.5)
        - 0.5 * log_det
        - 0.5 * p_f * (std::f64::consts::PI * nu).ln();
    let tail = -0.5 * (nu + p_f) * (1.0 + delta / nu).ln();
    Ok(norm + tail)
}

pub fn initialize_tmix_params(
    observations: &DMatrix<f64>,
    components: usize,
    lambda_pd: f64,
) -> Result<TmixParams> {
    if observations.nrows() == 0
        || observations.ncols() == 0
        || components == 0
        || lambda_pd < 0.0
        || !lambda_pd.is_finite()
    {
        return Err(EigenMixError::InvalidConfig);
    }
    let p = observations.nrows();
    let weights = DVector::from_element(components, 1.0 / (components as f64));
    let nus = DVector::from_element(components, 10.0);

    let mut mus = Vec::with_capacity(components);
    for i in 0..components {
        let col = i % observations.ncols();
        mus.push(observations.column(col).into_owned());
    }

    let mut sigmas = Vec::with_capacity(components);
    for _ in 0..components {
        sigmas.push(DMatrix::identity(p, p) * (1.0 + lambda_pd));
    }

    Ok(TmixParams {
        weights,
        mus,
        sigmas,
        nus,
    })
}

pub fn validate_tmix_params(params: &TmixParams, p: usize, tol: f64) -> Result<()> {
    if p == 0 || !tol.is_finite() || tol <= 0.0 {
        return Err(EigenMixError::InvalidConfig);
    }
    params.validate(p)?;

    let weight_sum: f64 = params.weights.iter().sum();
    if (weight_sum - 1.0).abs() > tol {
        return Err(EigenMixError::InvalidProbability);
    }
    for sigma in &params.sigmas {
        require_spd(sigma, tol)?;
    }
    Ok(())
}

pub fn log_multivariate_t_pdf(
    y: &DVector<f64>,
    mu: &DVector<f64>,
    sigma: &DMatrix<f64>,
    nu: f64,
    tol: f64,
) -> Result<f64> {
    if y.len() != mu.len() || sigma.nrows() != y.len() || sigma.ncols() != y.len() {
        return Err(EigenMixError::DimensionMismatch);
    }
    require_spd(sigma, tol)?;
    let delta = mahalanobis_squared(y, mu, sigma, tol)?;
    log_multivariate_t_pdf_from_delta(delta, sigma, nu, y.len(), tol)
}

pub fn tmix_estep(observations: &DMatrix<f64>, params: &TmixParams, tol: f64) -> Result<TmixEstep> {
    validate_finite_matrix("observations", observations)?;
    if observations.nrows() == 0 || observations.ncols() == 0 {
        return Err(EigenMixError::DimensionMismatch);
    }
    let p = observations.nrows();
    let n = observations.ncols();
    validate_tmix_params(params, p, tol)?;

    let g = params.weights.len();
    let mut resp = DMatrix::zeros(g, n);
    let mut tau = DMatrix::zeros(g, n);
    let mut log_likelihood = 0.0;

    for j in 0..n {
        let y = observations.column(j).into_owned();
        let mut log_terms = vec![0.0; g];

        for i in 0..g {
            let delta = mahalanobis_squared(&y, &params.mus[i], &params.sigmas[i], tol)?;
            let log_t =
                log_multivariate_t_pdf_from_delta(delta, &params.sigmas[i], params.nus[i], p, tol)?;
            log_terms[i] = params.weights[i].ln() + log_t;
            tau[(i, j)] = (params.nus[i] + p as f64) / (params.nus[i] + delta);
        }

        let lse = log_sum_exp(&log_terms);
        log_likelihood += lse;
        for i in 0..g {
            resp[(i, j)] = (log_terms[i] - lse).exp();
        }
    }

    if !log_likelihood.is_finite() {
        return Err(EigenMixError::NonFiniteInput);
    }

    Ok(TmixEstep {
        responsibilities: resp,
        tau,
        log_likelihood,
    })
}

pub fn update_weights(resp: &DMatrix<f64>) -> Result<DVector<f64>> {
    if resp.nrows() == 0 || resp.ncols() == 0 {
        return Err(EigenMixError::DimensionMismatch);
    }
    validate_finite_matrix("resp", resp)?;
    if resp.iter().any(|v| *v < 0.0) {
        return Err(EigenMixError::InvalidProbability);
    }

    let g = resp.nrows();
    let n = resp.ncols();
    let mut weights = DVector::zeros(g);

    for i in 0..g {
        weights[i] = resp.row(i).iter().sum::<f64>() / (n as f64);
    }

    let sum_w: f64 = weights.iter().sum();
    if sum_w <= f64::EPSILON || !sum_w.is_finite() {
        return Err(EigenMixError::InvalidProbability);
    }
    weights /= sum_w;
    Ok(weights)
}

pub fn update_means(
    observations: &DMatrix<f64>,
    resp: &DMatrix<f64>,
    tau: &DMatrix<f64>,
) -> Result<Vec<DVector<f64>>> {
    validate_finite_matrix("observations", observations)?;
    validate_finite_matrix("resp", resp)?;
    validate_finite_matrix("tau", tau)?;

    let p = observations.nrows();
    let n = observations.ncols();
    let g = resp.nrows();
    if resp.ncols() != n || tau.nrows() != g || tau.ncols() != n {
        return Err(EigenMixError::DimensionMismatch);
    }

    let mut mus = Vec::with_capacity(g);
    for i in 0..g {
        let mut numerator = DVector::zeros(p);
        let mut denominator = 0.0;
        for j in 0..n {
            let w = resp[(i, j)] * tau[(i, j)];
            numerator += observations.column(j).into_owned() * w;
            denominator += w;
        }
        if denominator <= f64::EPSILON || !denominator.is_finite() {
            return Err(EigenMixError::InvalidProbability);
        }
        mus.push(numerator / denominator);
    }
    Ok(mus)
}

pub fn update_covariances(
    observations: &DMatrix<f64>,
    mus: &[DVector<f64>],
    resp: &DMatrix<f64>,
    tau: Option<&DMatrix<f64>>,
    lambda_pd: f64,
) -> Result<Vec<DMatrix<f64>>> {
    if !lambda_pd.is_finite() || lambda_pd < 0.0 {
        return Err(EigenMixError::InvalidConfig);
    }
    validate_finite_matrix("observations", observations)?;
    validate_finite_matrix("resp", resp)?;

    let p = observations.nrows();
    let n = observations.ncols();
    let g = resp.nrows();
    if mus.len() != g || resp.ncols() != n || mus.iter().any(|mu| mu.len() != p) {
        return Err(EigenMixError::DimensionMismatch);
    }
    if let Some(tau_m) = tau {
        validate_finite_matrix("tau", tau_m)?;
        if tau_m.nrows() != g || tau_m.ncols() != n {
            return Err(EigenMixError::DimensionMismatch);
        }
    }

    let mut covariances = Vec::with_capacity(g);
    for i in 0..g {
        let n_i: f64 = resp.row(i).iter().sum();
        if n_i <= f64::EPSILON || !n_i.is_finite() {
            return Err(EigenMixError::InvalidProbability);
        }

        let mut cov = DMatrix::zeros(p, p);
        for j in 0..n {
            let tau_ij = tau.map_or(1.0, |t| t[(i, j)]);
            let w = resp[(i, j)] * tau_ij;
            let centered = observations.column(j).into_owned() - &mus[i];
            cov += (centered.clone() * centered.transpose()) * w;
        }

        cov /= n_i;
        cov += DMatrix::identity(p, p) * lambda_pd;
        cov = 0.5 * (&cov + cov.transpose());
        require_spd(&cov, INTERNAL_TOL)?;
        covariances.push(cov);
    }
    Ok(covariances)
}

// Backwards-compatible wrappers used by existing modules/tests.
pub fn log_multivariate_t_density(
    y: &DVector<f64>,
    mu: &DVector<f64>,
    sigma: &DMatrix<f64>,
    nu: f64,
    tolerance: f64,
) -> Result<f64> {
    log_multivariate_t_pdf(y, mu, sigma, nu, tolerance)
}

pub fn responsibilities(
    observations: &DMatrix<f64>,
    params: &TmixParams,
    tolerance: f64,
) -> Result<DMatrix<f64>> {
    Ok(tmix_estep(observations, params, tolerance)?.responsibilities)
}

pub fn tau_weights(
    observations: &DMatrix<f64>,
    params: &TmixParams,
    tolerance: f64,
) -> Result<DMatrix<f64>> {
    Ok(tmix_estep(observations, params, tolerance)?.tau)
}

pub fn update_covariances_regularized(
    observations: &DMatrix<f64>,
    responsibilities: &DMatrix<f64>,
    mus: &[DVector<f64>],
    lambda_pd: f64,
) -> Result<Vec<DMatrix<f64>>> {
    update_covariances(observations, mus, responsibilities, None, lambda_pd)
}

#[cfg(test)]
mod tests {
    use nalgebra::{DMatrix, DVector};

    use super::{
        TmixParams, log_multivariate_t_pdf, tmix_estep, update_covariances, update_means,
        update_weights, validate_tmix_params,
    };

    fn sample_params() -> TmixParams {
        TmixParams {
            weights: DVector::from_vec(vec![0.5, 0.5]),
            mus: vec![
                DVector::from_vec(vec![0.0, 0.0]),
                DVector::from_vec(vec![1.0, 1.0]),
            ],
            sigmas: vec![DMatrix::identity(2, 2), DMatrix::identity(2, 2)],
            nus: DVector::from_vec(vec![5.0, 7.0]),
        }
    }

    #[test]
    fn log_pdf_finite() {
        let y = DVector::from_vec(vec![0.5, -0.25]);
        let params = sample_params();
        let v = log_multivariate_t_pdf(&y, &params.mus[0], &params.sigmas[0], params.nus[0], 1e-8)
            .expect("log pdf");
        assert!(v.is_finite());
    }

    #[test]
    fn estep_resp_normalizes_per_observation() {
        let obs = DMatrix::from_row_slice(2, 3, &[0.0, 1.0, 2.0, 0.0, 1.0, 2.0]);
        let params = sample_params();
        let estep = tmix_estep(&obs, &params, 1e-8).expect("estep");
        for j in 0..estep.responsibilities.ncols() {
            let s: f64 = estep.responsibilities.column(j).iter().sum();
            assert!((s - 1.0).abs() < 1e-8);
        }
        assert!(estep.log_likelihood.is_finite());
    }

    #[test]
    fn updates_shapes_and_probability() {
        let obs = DMatrix::from_row_slice(2, 4, &[0.0, 1.0, 2.0, 1.5, 0.0, 1.0, 2.0, 1.5]);
        let params = sample_params();
        validate_tmix_params(&params, 2, 1e-8).expect("params valid");

        let estep = tmix_estep(&obs, &params, 1e-8).expect("estep");
        let w = update_weights(&estep.responsibilities).expect("weights");
        let s: f64 = w.iter().sum();
        assert!((s - 1.0).abs() < 1e-8);

        let mus = update_means(&obs, &estep.responsibilities, &estep.tau).expect("means");
        assert_eq!(mus.len(), 2);
        assert!(mus.iter().all(|m| m.len() == 2));

        let covs = update_covariances(&obs, &mus, &estep.responsibilities, Some(&estep.tau), 1e-6)
            .expect("covariances");
        assert_eq!(covs.len(), 2);
        assert!(covs.iter().all(|c| c.nrows() == 2 && c.ncols() == 2));
    }
}
