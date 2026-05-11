use rand::Rng;

use crate::core::{ActionBatch, EacError, Scalar, validate_finite_slice, validate_probability};
use crate::stochastic::uniform01;

#[derive(Debug, Clone, PartialEq)]
pub struct MixedActions {
    pub actions: ActionBatch,
    pub used_explorer: Vec<bool>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActionBounds {
    pub low: Vec<Scalar>,
    pub high: Vec<Scalar>,
}

pub fn mix_actor_explorer_actions<R: Rng + ?Sized>(
    rng: &mut R,
    actor: &ActionBatch,
    explorer: &ActionBatch,
    explorer_probability: Scalar,
) -> Result<MixedActions, EacError> {
    actor.validate()?;
    explorer.validate()?;
    validate_probability("explorer_probability", explorer_probability)?;

    if actor.batch != explorer.batch {
        return Err(EacError::LengthMismatch {
            name: "explorer.batch",
            expected: actor.batch,
            actual: explorer.batch,
        });
    }

    if actor.action_dim != explorer.action_dim {
        return Err(EacError::LengthMismatch {
            name: "explorer.action_dim",
            expected: actor.action_dim,
            actual: explorer.action_dim,
        });
    }

    let mut values = Vec::with_capacity(actor.values.len());
    let mut used_explorer = Vec::with_capacity(actor.batch);

    for row in 0..actor.batch {
        let u = uniform01(rng);
        let choose_explorer = u <= explorer_probability;
        used_explorer.push(choose_explorer);

        let row_start = row * actor.action_dim;
        let row_end = row_start + actor.action_dim;
        let src = if choose_explorer {
            &explorer.values[row_start..row_end]
        } else {
            &actor.values[row_start..row_end]
        };

        values.extend_from_slice(src);
    }

    let actions = ActionBatch {
        values,
        batch: actor.batch,
        action_dim: actor.action_dim,
    };
    actions.validate()?;

    Ok(MixedActions {
        actions,
        used_explorer,
    })
}

pub fn add_action_noise(actions: &ActionBatch, noise: &[Scalar]) -> Result<ActionBatch, EacError> {
    actions.validate()?;
    validate_finite_slice("noise", noise)?;

    if noise.len() != actions.values.len() {
        return Err(EacError::LengthMismatch {
            name: "noise",
            expected: actions.values.len(),
            actual: noise.len(),
        });
    }

    let mut values = Vec::with_capacity(actions.values.len());
    for (index, (&a, &eps)) in actions.values.iter().zip(noise.iter()).enumerate() {
        let noisy = a + eps;
        if !noisy.is_finite() {
            return Err(EacError::NonFiniteValue {
                name: "noisy_actions",
                index,
            });
        }
        values.push(noisy);
    }

    Ok(ActionBatch {
        values,
        batch: actions.batch,
        action_dim: actions.action_dim,
    })
}

pub fn clip_actions(actions: &ActionBatch, bounds: &ActionBounds) -> Result<ActionBatch, EacError> {
    actions.validate()?;
    validate_action_bounds(bounds, actions.action_dim)?;

    let mut clipped = Vec::with_capacity(actions.values.len());
    for row in 0..actions.batch {
        for col in 0..actions.action_dim {
            let idx = row * actions.action_dim + col;
            let value = actions.values[idx].clamp(bounds.low[col], bounds.high[col]);
            if !value.is_finite() {
                return Err(EacError::NonFiniteValue {
                    name: "clipped_actions",
                    index: idx,
                });
            }
            clipped.push(value);
        }
    }

    Ok(ActionBatch {
        values: clipped,
        batch: actions.batch,
        action_dim: actions.action_dim,
    })
}

pub fn add_noise_and_clip(
    actions: &ActionBatch,
    noise: &[Scalar],
    bounds: Option<&ActionBounds>,
) -> Result<ActionBatch, EacError> {
    let noisy = add_action_noise(actions, noise)?;
    match bounds {
        Some(b) => clip_actions(&noisy, b),
        None => Ok(noisy),
    }
}

pub fn validate_action_bounds(bounds: &ActionBounds, action_dim: usize) -> Result<(), EacError> {
    if action_dim == 0 {
        return Err(EacError::InvalidDimension);
    }

    if bounds.low.len() != action_dim {
        return Err(EacError::LengthMismatch {
            name: "bounds.low",
            expected: action_dim,
            actual: bounds.low.len(),
        });
    }

    if bounds.high.len() != action_dim {
        return Err(EacError::LengthMismatch {
            name: "bounds.high",
            expected: action_dim,
            actual: bounds.high.len(),
        });
    }

    validate_finite_slice("bounds.low", &bounds.low)?;
    validate_finite_slice("bounds.high", &bounds.high)?;

    for (index, (&low, &high)) in bounds.low.iter().zip(bounds.high.iter()).enumerate() {
        if low > high {
            return Err(EacError::InvalidActionBounds);
        }
        if !low.is_finite() || !high.is_finite() {
            return Err(EacError::NonFiniteValue {
                name: "bounds",
                index,
            });
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stochastic::seeded_rng;
    use approx::assert_abs_diff_eq;

    fn actor_actions() -> ActionBatch {
        ActionBatch {
            values: vec![1.0, 2.0, 3.0, 4.0],
            batch: 2,
            action_dim: 2,
        }
    }

    fn explorer_actions() -> ActionBatch {
        ActionBatch {
            values: vec![10.0, 20.0, 30.0, 40.0],
            batch: 2,
            action_dim: 2,
        }
    }

    #[test]
    fn p_zero_always_actor() {
        let mut rng = seeded_rng(11);
        let mixed =
            mix_actor_explorer_actions(&mut rng, &actor_actions(), &explorer_actions(), 0.0)
                .expect("mixing should succeed");

        assert_eq!(mixed.actions.values, actor_actions().values);
        assert_eq!(mixed.used_explorer, vec![false, false]);
    }

    #[test]
    fn p_one_always_explorer() {
        let mut rng = seeded_rng(11);
        let mixed =
            mix_actor_explorer_actions(&mut rng, &actor_actions(), &explorer_actions(), 1.0)
                .expect("mixing should succeed");

        assert_eq!(mixed.actions.values, explorer_actions().values);
        assert_eq!(mixed.used_explorer, vec![true, true]);
    }

    #[test]
    fn hand_checkable_seeded_mixing() {
        let actor = ActionBatch {
            values: vec![1.0, 1.1, 2.0, 2.1, 3.0, 3.1],
            batch: 3,
            action_dim: 2,
        };
        let explorer = ActionBatch {
            values: vec![10.0, 10.1, 20.0, 20.1, 30.0, 30.1],
            batch: 3,
            action_dim: 2,
        };
        let p = 0.4;

        let mut rng_mix = seeded_rng(999);
        let mixed = mix_actor_explorer_actions(&mut rng_mix, &actor, &explorer, p)
            .expect("mixing should succeed");

        let mut rng_ref = seeded_rng(999);
        let mut expected_flags = Vec::new();
        let mut expected_values = Vec::new();
        for row in 0..actor.batch {
            let use_explorer = uniform01(&mut rng_ref) <= p;
            expected_flags.push(use_explorer);

            let start = row * actor.action_dim;
            let end = start + actor.action_dim;
            if use_explorer {
                expected_values.extend_from_slice(&explorer.values[start..end]);
            } else {
                expected_values.extend_from_slice(&actor.values[start..end]);
            }
        }

        assert_eq!(mixed.used_explorer, expected_flags);
        assert_eq!(mixed.actions.values, expected_values);
    }

    #[test]
    fn shape_mismatch_rejected() {
        let actor = actor_actions();
        let explorer = ActionBatch {
            values: vec![10.0, 20.0, 30.0],
            batch: 3,
            action_dim: 1,
        };

        let mut rng = seeded_rng(7);
        let result = mix_actor_explorer_actions(&mut rng, &actor, &explorer, 0.5);
        assert_eq!(
            result,
            Err(EacError::LengthMismatch {
                name: "explorer.batch",
                expected: 2,
                actual: 3,
            })
        );
    }

    #[test]
    fn noise_addition_hand_checkable() {
        let actions = actor_actions();
        let noise = vec![0.1, -0.1, 0.5, -0.5];

        let noisy = add_action_noise(&actions, &noise).expect("noise add should work");
        assert_abs_diff_eq!(noisy.values[0], 1.1, epsilon = 1e-12);
        assert_abs_diff_eq!(noisy.values[1], 1.9, epsilon = 1e-12);
        assert_abs_diff_eq!(noisy.values[2], 3.5, epsilon = 1e-12);
        assert_abs_diff_eq!(noisy.values[3], 3.5, epsilon = 1e-12);
    }

    #[test]
    fn noise_length_mismatch_rejected() {
        let actions = actor_actions();
        let result = add_action_noise(&actions, &[0.1]);
        assert_eq!(
            result,
            Err(EacError::LengthMismatch {
                name: "noise",
                expected: 4,
                actual: 1,
            })
        );
    }

    #[test]
    fn clip_actions_hand_checkable() {
        let actions = ActionBatch {
            values: vec![-2.0, 3.0, 0.2, 10.0],
            batch: 2,
            action_dim: 2,
        };
        let bounds = ActionBounds {
            low: vec![-1.0, 0.0],
            high: vec![1.0, 5.0],
        };

        let clipped = clip_actions(&actions, &bounds).expect("clip should succeed");
        assert_eq!(clipped.values, vec![-1.0, 3.0, 0.2, 5.0]);
    }

    #[test]
    fn invalid_bounds_rejected() {
        let actions = actor_actions();
        let bounds = ActionBounds {
            low: vec![1.0, 2.0],
            high: vec![0.0, 3.0],
        };

        let result = clip_actions(&actions, &bounds);
        assert_eq!(result, Err(EacError::InvalidActionBounds));
    }

    #[test]
    fn numeric_stability_extreme_noise() {
        let actions = ActionBatch {
            values: vec![Scalar::MAX],
            batch: 1,
            action_dim: 1,
        };
        let noise = vec![Scalar::MAX];

        let result = add_action_noise(&actions, &noise);
        assert_eq!(
            result,
            Err(EacError::NonFiniteValue {
                name: "noisy_actions",
                index: 0,
            })
        );
    }

    #[test]
    fn tolerance_correctness_after_noise() {
        let actions = ActionBatch {
            values: vec![0.3, -0.2],
            batch: 1,
            action_dim: 2,
        };
        let noise = vec![0.1, 0.2];
        let out = add_noise_and_clip(&actions, &noise, None).expect("operation should succeed");

        assert_abs_diff_eq!(out.values[0], 0.4, epsilon = 1e-12);
        assert_abs_diff_eq!(out.values[1], 0.0, epsilon = 1e-12);
    }
}

#[cfg(all(test, feature = "proptest"))]
mod property_tests {
    use super::*;
    use crate::stochastic::seeded_rng;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn p_zero_always_selects_actor(
            batch in 1usize..32,
            action_dim in 1usize..8,
            seed in any::<u64>(),
        ) {
            let len = batch * action_dim;
            let actor = ActionBatch {
                values: (0..len).map(|i| i as Scalar).collect(),
                batch,
                action_dim,
            };
            let explorer = ActionBatch {
                values: (0..len).map(|i| 10_000.0 + i as Scalar).collect(),
                batch,
                action_dim,
            };

            let mut rng = seeded_rng(seed);
            let mixed = mix_actor_explorer_actions(&mut rng, &actor, &explorer, 0.0)
                .expect("mix should succeed");

            prop_assert_eq!(mixed.actions.values, actor.values);
            prop_assert!(mixed.used_explorer.iter().all(|&x| !x));
        }

        #[test]
        fn p_one_always_selects_explorer(
            batch in 1usize..32,
            action_dim in 1usize..8,
            seed in any::<u64>(),
        ) {
            let len = batch * action_dim;
            let actor = ActionBatch {
                values: (0..len).map(|i| i as Scalar).collect(),
                batch,
                action_dim,
            };
            let explorer = ActionBatch {
                values: (0..len).map(|i| 10_000.0 + i as Scalar).collect(),
                batch,
                action_dim,
            };

            let mut rng = seeded_rng(seed);
            let mixed = mix_actor_explorer_actions(&mut rng, &actor, &explorer, 1.0)
                .expect("mix should succeed");

            prop_assert_eq!(mixed.actions.values, explorer.values);
            prop_assert!(mixed.used_explorer.iter().all(|&x| x));
        }

        #[test]
        fn clipped_output_satisfies_bounds(
            batch in 1usize..24,
            action_dim in 1usize..8,
            seed in any::<u64>(),
        ) {
            let len = batch * action_dim;
            let actions = ActionBatch {
                values: (0..len).map(|i| (i as Scalar) - 100.0).collect(),
                batch,
                action_dim,
            };
            let bounds = ActionBounds {
                low: vec![-1.0; action_dim],
                high: vec![1.0; action_dim],
            };

            let noise = vec![0.0; len];
            let mut rng = seeded_rng(seed);
            let _ = uniform01(&mut rng);
            let clipped = add_noise_and_clip(&actions, &noise, Some(&bounds)).expect("clip should succeed");
            prop_assert!(clipped.values.iter().all(|&v| (-1.0..=1.0).contains(&v)));
        }

        #[test]
        fn adding_zero_noise_is_identity(
            batch in 1usize..32,
            action_dim in 1usize..8,
        ) {
            let len = batch * action_dim;
            let actions = ActionBatch {
                values: (0..len).map(|i| (i as Scalar) * 0.01 - 2.0).collect(),
                batch,
                action_dim,
            };

            let out = add_action_noise(&actions, &vec![0.0; len]).expect("add noise should succeed");
            prop_assert_eq!(out.values, actions.values);
            prop_assert_eq!(out.batch, actions.batch);
            prop_assert_eq!(out.action_dim, actions.action_dim);
        }

        #[test]
        fn mixing_preserves_shape(
            batch in 1usize..32,
            action_dim in 1usize..8,
            p in 0.0f64..=1.0f64,
            seed in any::<u64>(),
        ) {
            let len = batch * action_dim;
            let actor = ActionBatch {
                values: (0..len).map(|i| i as Scalar).collect(),
                batch,
                action_dim,
            };
            let explorer = ActionBatch {
                values: (0..len).map(|i| -(i as Scalar)).collect(),
                batch,
                action_dim,
            };

            let mut rng = seeded_rng(seed);
            let mixed = mix_actor_explorer_actions(&mut rng, &actor, &explorer, p)
                .expect("mix should succeed");

            prop_assert_eq!(mixed.actions.batch, batch);
            prop_assert_eq!(mixed.actions.action_dim, action_dim);
            prop_assert_eq!(mixed.actions.values.len(), len);
            prop_assert_eq!(mixed.used_explorer.len(), batch);
        }
    }
}
