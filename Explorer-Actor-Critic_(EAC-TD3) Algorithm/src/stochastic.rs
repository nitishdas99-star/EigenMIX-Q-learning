use std::f64::consts::PI;

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::core::{EacError, Scalar, validate_clip, validate_noise_scale, validate_probability};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseConfig {
    pub sigma: Scalar,
    pub clip: Option<Scalar>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProbabilitySchedule {
    pub start: Scalar,
    pub end: Scalar,
    pub steps: usize,
}

pub fn seeded_rng(seed: u64) -> StdRng {
    StdRng::seed_from_u64(seed)
}

pub fn uniform01<R: Rng + ?Sized>(rng: &mut R) -> Scalar {
    rng.r#gen::<Scalar>()
}

pub fn standard_normal<R: Rng + ?Sized>(rng: &mut R) -> Scalar {
    // Box-Muller transform using two independent uniform samples.
    let u1 = uniform01(rng).clamp(Scalar::MIN_POSITIVE, 1.0 - Scalar::EPSILON);
    let u2 = uniform01(rng);

    let radius = (-2.0 * u1.ln()).sqrt();
    let theta = 2.0 * PI * u2;
    radius * theta.cos()
}

pub fn gaussian_noise<R: Rng + ?Sized>(
    rng: &mut R,
    len: usize,
    sigma: Scalar,
) -> Result<Vec<Scalar>, EacError> {
    validate_noise_scale(sigma)?;

    if sigma == 0.0 {
        return Ok(vec![0.0; len]);
    }

    let mut noise = Vec::with_capacity(len);
    for index in 0..len {
        let value = sigma * standard_normal(rng);
        if !value.is_finite() {
            return Err(EacError::NonFiniteValue {
                name: "gaussian_noise",
                index,
            });
        }
        noise.push(value);
    }

    Ok(noise)
}

pub fn clipped_gaussian_noise<R: Rng + ?Sized>(
    rng: &mut R,
    len: usize,
    sigma: Scalar,
    clip: Scalar,
) -> Result<Vec<Scalar>, EacError> {
    validate_noise_scale(sigma)?;
    validate_clip(clip)?;

    let mut values = gaussian_noise(rng, len, sigma)?;
    for (index, value) in values.iter_mut().enumerate() {
        *value = value.clamp(-clip, clip);
        if !value.is_finite() {
            return Err(EacError::NonFiniteValue {
                name: "clipped_gaussian_noise",
                index,
            });
        }
    }

    Ok(values)
}

pub fn scheduled_probability(
    schedule: ProbabilitySchedule,
    step: usize,
) -> Result<Scalar, EacError> {
    validate_probability("schedule.start", schedule.start)?;
    validate_probability("schedule.end", schedule.end)?;

    if schedule.steps == 0 {
        return Err(EacError::InvalidDimension);
    }

    let ratio = (step as Scalar) / (schedule.steps as Scalar);
    let raw = schedule.start + (schedule.end - schedule.start) * ratio;

    let min_bound = schedule.start.min(schedule.end);
    let max_bound = schedule.start.max(schedule.end);
    let p = raw.clamp(min_bound, max_bound);

    validate_probability("scheduled_probability", p)?;
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;

    #[test]
    fn seeded_rng_is_deterministic() {
        let mut a = seeded_rng(42);
        let mut b = seeded_rng(42);

        let seq_a: Vec<Scalar> = (0..32).map(|_| uniform01(&mut a)).collect();
        let seq_b: Vec<Scalar> = (0..32).map(|_| uniform01(&mut b)).collect();

        assert_eq!(seq_a, seq_b);
    }

    #[test]
    fn uniform_range_valid() {
        let mut rng = seeded_rng(7);
        for _ in 0..10_000 {
            let u = uniform01(&mut rng);
            assert!(u >= 0.0);
            assert!(u < 1.0);
            assert!(u.is_finite());
        }
    }

    #[test]
    fn gaussian_zero_sigma_returns_zeros() {
        let mut rng = seeded_rng(1);
        let noise = gaussian_noise(&mut rng, 128, 0.0).expect("zero sigma must be valid");
        assert_eq!(noise, vec![0.0; 128]);
    }

    #[test]
    fn negative_sigma_rejected() {
        let mut rng = seeded_rng(1);
        let result = gaussian_noise(&mut rng, 8, -0.1);
        assert_eq!(result, Err(EacError::InvalidNoiseScale { value: -0.1 }));
    }

    #[test]
    fn clipped_noise_respects_bounds() {
        let mut rng = seeded_rng(1234);
        let clip = 0.75;
        let noise = clipped_gaussian_noise(&mut rng, 8_192, 1.5, clip).expect("valid config");
        assert!(noise.iter().all(|&v| v.abs() <= clip));
    }

    #[test]
    fn negative_clip_rejected() {
        let mut rng = seeded_rng(1);
        let result = clipped_gaussian_noise(&mut rng, 16, 1.0, -0.5);
        assert_eq!(result, Err(EacError::InvalidClip { value: -0.5 }));
    }

    #[test]
    fn schedule_hand_checkable_midpoint() {
        let schedule = ProbabilitySchedule {
            start: 0.2,
            end: 1.0,
            steps: 100,
        };

        let p = scheduled_probability(schedule, 50).expect("valid schedule");
        assert_abs_diff_eq!(p, 0.6, epsilon = 1e-12);
    }

    #[test]
    fn schedule_clamps_after_end() {
        let schedule = ProbabilitySchedule {
            start: 0.2,
            end: 1.0,
            steps: 100,
        };

        let p = scheduled_probability(schedule, 10_000).expect("valid schedule");
        assert_abs_diff_eq!(p, 1.0, epsilon = 1e-12);
    }

    #[test]
    fn tolerance_correctness_for_box_muller() {
        let mut rng = seeded_rng(2024);
        let n = 25_000;
        let samples: Vec<Scalar> = (0..n).map(|_| standard_normal(&mut rng)).collect();

        let mean = samples.iter().sum::<Scalar>() / n as Scalar;
        let variance = samples
            .iter()
            .map(|x| {
                let d = x - mean;
                d * d
            })
            .sum::<Scalar>()
            / n as Scalar;

        assert_abs_diff_eq!(mean, 0.0, epsilon = 0.03);
        assert_abs_diff_eq!(variance, 1.0, epsilon = 0.07);
    }
}

#[cfg(all(test, feature = "proptest"))]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn valid_schedules_always_output_probability_in_unit_interval(
            start in 0.0f64..=1.0f64,
            end in 0.0f64..=1.0f64,
            steps in 1usize..500,
            step in 0usize..2000,
        ) {
            let schedule = ProbabilitySchedule { start, end, steps };
            let p = scheduled_probability(schedule, step).expect("schedule should be valid");
            prop_assert!((0.0..=1.0).contains(&p));
        }

        #[test]
        fn schedule_monotonicity_follows_start_end_ordering(
            start in 0.0f64..=1.0f64,
            end in 0.0f64..=1.0f64,
            steps in 1usize..400,
            step_a in 0usize..1200,
            step_b in 0usize..1200,
        ) {
            let schedule = ProbabilitySchedule { start, end, steps };
            let lo = step_a.min(step_b);
            let hi = step_a.max(step_b);
            let p_lo = scheduled_probability(schedule, lo).expect("schedule should be valid");
            let p_hi = scheduled_probability(schedule, hi).expect("schedule should be valid");

            if start <= end {
                prop_assert!(p_lo <= p_hi + 1e-12);
            } else {
                prop_assert!(p_lo + 1e-12 >= p_hi);
            }
        }

        #[test]
        fn clipped_noise_satisfies_absolute_bound(
            sigma in 0.0f64..5.0f64,
            clip in 0.0f64..5.0f64,
            len in 0usize..512,
            seed in any::<u64>(),
        ) {
            let mut rng = seeded_rng(seed);
            let noise = clipped_gaussian_noise(&mut rng, len, sigma, clip)
                .expect("valid noise config should succeed");
            prop_assert!(noise.iter().all(|&x| x.abs() <= clip));
        }
    }
}
