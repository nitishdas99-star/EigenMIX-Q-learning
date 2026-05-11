use eigenmix_qlearn::regularizer::regularized_q_update;
use nalgebra::DMatrix;

#[test]
fn regularized_update_reduces_norm_when_lambda_positive() {
    let q = DMatrix::from_row_slice(2, 2, &[2.0, 0.0, 0.0, 1.0]);
    let sigma = DMatrix::identity(2, 2);

    let q_reg = regularized_q_update(&q, &sigma, 0.5, 1e-10).expect("regularized update");
    let norm_old = q.norm_squared();
    let norm_new = q_reg.norm_squared();
    assert!(norm_new <= norm_old + 1e-10);
}
