use eigenmix_qlearn::core::TmixParams;
use eigenmix_qlearn::tmix::{responsibilities, update_covariances_regularized};
use nalgebra::{DMatrix, DVector};

#[test]
fn tmix_responsibility_normalization_end_to_end() {
    let observations = DMatrix::from_row_slice(2, 3, &[0.0, 1.0, 2.0, 0.0, 1.0, 2.0]);
    let params = TmixParams {
        weights: DVector::from_vec(vec![0.5, 0.5]),
        mus: vec![
            DVector::from_vec(vec![0.0, 0.0]),
            DVector::from_vec(vec![2.0, 2.0]),
        ],
        sigmas: vec![DMatrix::identity(2, 2), DMatrix::identity(2, 2)],
        nus: DVector::from_vec(vec![5.0, 5.0]),
    };

    let z = responsibilities(&observations, &params, 1e-10).expect("responsibilities");
    for col in 0..z.ncols() {
        let sum = z.column(col).iter().sum::<f64>();
        assert!((sum - 1.0).abs() < 1e-8);
    }

    let covs = update_covariances_regularized(&observations, &z, &params.mus, 1e-6)
        .expect("covariance update");
    assert_eq!(covs.len(), 2);
    assert!(covs.iter().all(|c| c.nrows() == 2 && c.ncols() == 2));
}
