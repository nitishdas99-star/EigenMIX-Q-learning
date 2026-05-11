# EigenMIX Q-learning

`eigenmix_qlearn` is a Rust library for deterministic, tabular EigenMIX Q-learning. It combines a standard Q-learning style Bellman update with a Student-t mixture model, covariance eigendecomposition, and covariance-aware regularization of Q-values.

The crate is intended for small and medium tabular reinforcement learning experiments, algorithm prototyping, and regression testing of EigenMIX-style update mechanics. It is not a deep RL framework: it does not provide neural function approximation, replay buffers, stochastic environment sampling, GPU kernels, or built-in exploration policies.

## Repository Purpose

This repository implements the pieces needed to train a deterministic tabular Q-learning model whose update is shaped by covariance structure learned from observation vectors.

The implementation provides:

- finite-state, finite-action Q matrices;
- action masks for invalid actions;
- deterministic greedy policy extraction;
- baseline scalar and tabular Q-learning update helpers;
- TMIX, a Student-t mixture model over state observation vectors;
- covariance matrix validation, regularization, and eigendecomposition;
- EigenMIX one-step Q updates using transformed scores and values;
- a full trainer that alternates TMIX covariance fitting with regularized Q updates;
- unit and integration tests for determinism, convergence behavior, covariance handling, and validation failures.

## Current Status

This is a library crate. The public API is exported from `src/lib.rs`.

There is one runnable example:

```bash
cargo run --example small_grid
```

There is one Criterion benchmark:

```bash
cargo bench --features bench
```

The implementation is deterministic for fixed inputs. Repeated calls with the same matrices, masks, rewards, transitions, and configuration should produce identical Q matrices and policies.

## Algorithm Overview

The main trainer is `train_eigenmix_qlearning`.

For each training iteration, it performs this loop:

1. Validate configuration, Q matrix dimensions, action mask shape, and observation matrix shape.
2. Run the TMIX E-step on the observation matrix.
3. Update TMIX mixture weights, means, and covariance matrices.
4. Add positive-definite ridge regularization to covariances through `lambda_pd`.
5. Eigendecompose every covariance matrix.
6. Select the active TMIX component by largest mixture weight.
7. Sweep every state and every valid action in deterministic index order.
8. Query user-provided reward and transition models.
9. Apply one EigenMIX Q update for each valid state-action transition.
10. Track squared Q delta and eigen-volume delta.
11. Stop early when both convergence thresholds are satisfied.

Training stops when:

```text
final_q_delta <= epsilon_q
final_eigen_delta <= epsilon_lambda
```

If the thresholds are not reached, the trainer returns after `max_iterations` with `converged: false`.

## Data Shapes

The crate uses dynamic matrices and vectors from `nalgebra`.

| Symbol | Meaning | Rust representation |
| --- | --- | --- |
| `S` | number of states | `initial_q.nrows()` |
| `A` | number of actions | `initial_q.ncols()` |
| `N` | number of observation columns | `observations.ncols()` |
| `G` | number of TMIX components | `EigenMixConfig::components` |

Required shapes:

| Value | Shape | Requirement |
| --- | --- | --- |
| `initial_q` | `S x A` | finite entries |
| `ActionMask` | `S x A` | every state has at least one valid action |
| `observations` | `S x N` | finite entries, non-empty |
| each TMIX mean | `S` | finite entries |
| each TMIX covariance | `S x S` | symmetric positive definite |

Each column of `observations` is treated as one observation vector over the state dimension.

## Crate Layout

| Path | Purpose |
| --- | --- |
| `src/lib.rs` | Public module exports and common re-exports. |
| `src/core.rs` | Core types, config, errors, action masks, validation, and training report. |
| `src/mdp.rs` | Reward trait, greedy action/policy helpers, and standard Q-learning updates. |
| `src/tmix.rs` | Student-t mixture density, E-step, responsibilities, tau weights, means, and covariance updates. |
| `src/eigen.rs` | Covariance eigendecomposition, reconstruction, condition numbers, and diagonalization objective. |
| `src/linalg.rs` | SPD checks, Cholesky solves, Mahalanobis distance, Frobenius norm, trace terms, and log determinants. |
| `src/regularizer.rs` | Regularized Q objective, closed-form Q solution, condition penalty, and constraint checks. |
| `src/eigenmix_update.rs` | One-step EigenMIX Q update with transformed targets, TD clipping, regularization, and momentum. |
| `src/trainer.rs` | Full deterministic training loop. |
| `examples/small_grid.rs` | Minimal end-to-end example. |
| `tests/` | Integration tests for determinism, convergence, covariance, and update behavior. |
| `benches/trainer_bench.rs` | Criterion benchmark for the trainer. |

## Installation

Install a Rust toolchain that supports Rust edition 2024, then build:

```bash
cargo build
```

To use this crate as a local dependency from another Rust project:

```toml
[dependencies]
eigenmix_qlearn = { path = "../EigenMIX-Q-learning-Algorithm" }
```

## Quick Start

Run the included example:

```bash
cargo run --example small_grid
```

The example prints:

```text
iterations: 25
converged: false
policy: [0, 0, 0, 0]
```

`converged: false` is not a runtime error. It means the configured convergence thresholds were not met before `max_iterations`.

## Minimal Library Example

```rust
use eigenmix_qlearn::{
    ActionMask, EigenMixConfig, RewardModel, TransitionModel, train_eigenmix_qlearning,
};
use nalgebra::DMatrix;

struct MyReward;

impl RewardModel for MyReward {
    fn reward(&self, state: usize, action: usize) -> f64 {
        if state == action { 1.0 } else { 0.0 }
    }
}

struct MyTransition;

impl TransitionModel for MyTransition {
    fn next_state(&self, state: usize, action: usize) -> usize {
        (state + action) % 2
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let q0 = DMatrix::zeros(2, 2);
    let observations = DMatrix::from_row_slice(
        2,
        3,
        &[
            0.0, 1.0, 0.5,
            0.0, 1.0, 0.5,
        ],
    );
    let action_mask = ActionMask::new(vec![
        vec![true, true],
        vec![true, true],
    ])?;

    let config = EigenMixConfig {
        components: 1,
        max_iterations: 20,
        ..EigenMixConfig::default()
    };

    let report = train_eigenmix_qlearning(
        &q0,
        &observations,
        &action_mask,
        &MyReward,
        &MyTransition,
        &config,
    )?;

    println!("Q matrix: {}", report.q);
    println!("greedy policy: {:?}", report.policy);
    println!("converged: {}", report.converged);
    Ok(())
}
```

## Public API Entry Points

The most important public functions and traits are:

| API | Purpose |
| --- | --- |
| `train_eigenmix_qlearning` | Runs the complete trainer and returns a `TrainingReport`. |
| `ActionMask::new` | Builds and validates valid-action masks. |
| `greedy_action` | Returns the best valid action for one state. |
| `greedy_policy` | Returns one greedy action per state. |
| `standard_q_update_scalar` | Baseline scalar Q-learning update. |
| `standard_q_update_at` | Baseline tabular Q-learning update at one state-action pair. |
| `eigenmix_update_one` | Runs one EigenMIX update for one transition. |
| `decompose_covariance` | Eigendecomposes a symmetric positive definite covariance matrix. |
| `regularized_q_solution` | Computes the closed-form covariance-regularized Q matrix. |
| `tmix_estep` | Computes responsibilities, tau weights, and log likelihood. |

Reward and transition dynamics are supplied by user code:

```rust
pub trait RewardModel {
    fn reward(&self, state: usize, action: usize) -> f64;
}

pub trait TransitionModel {
    fn next_state(&self, state: usize, action: usize) -> usize;
}
```

## Configuration

`EigenMixConfig::default()` is valid.

| Field | Default | Valid range | Meaning |
| --- | ---: | --- | --- |
| `alpha` | `0.1` | `(0, 1]` | Learning rate for the TD update. |
| `gamma` | `0.95` | `[0, 1)` | Discount factor. |
| `beta` | `0.9` | `[0, 1)` | Momentum coefficient applied as `beta * (q_t - q_prev)`. |
| `lambda_reg` | `0.01` | `>= 0` | Strength of covariance-aware Q regularization. |
| `lambda_pd` | `1e-6` | `>= 0` | Positive-definite diagonal ridge for TMIX covariances. |
| `step_penalty` | `0.0` | `>= 0` | Penalty subtracted from reward before target construction. |
| `td_clip` | `0.0` | `>= 0` | TD-error clipping threshold. `0.0` disables clipping. |
| `target_mix_prev` | `0.5` | `[0, 1]` | Blend between current and previous transformed target estimates. |
| `epsilon_q` | `1e-8` | `> 0` | Q-delta convergence threshold. |
| `epsilon_lambda` | `1e-8` | `> 0` | Eigen-volume convergence threshold. |
| `constraint_c` | `1e9` | `> 0` | Upper bound used in Q constraint checks. |
| `max_iterations` | `500` | `> 0` | Maximum training iterations. |
| `components` | `1` | `> 0` | Number of TMIX components. |
| `tolerance` | `1e-8` | `> 0` | Numerical tolerance for validation and linear algebra. |

## Important Types

### `ActionMask`

`ActionMask` stores valid actions as `Vec<Vec<bool>>`.

Validation rules:

- at least one state row;
- at least one action column;
- all rows have the same width;
- every state has at least one valid action.

Greedy action selection ignores invalid actions and breaks ties by selecting the lowest action index.

### `TmixParams`

`TmixParams` stores:

| Field | Meaning |
| --- | --- |
| `weights` | Positive mixture weights that sum to one. |
| `mus` | Component mean vectors, each length `S`. |
| `sigmas` | Component covariance matrices, each `S x S`. |
| `nus` | Positive Student-t degrees-of-freedom values. |

### `EigenCovariance`

`EigenCovariance` stores:

| Field | Meaning |
| --- | --- |
| `volume` | Geometric mean of raw covariance eigenvalues. |
| `eigenvectors` | Eigenvector matrix sorted by descending eigenvalue. |
| `normalized_eigenvalues` | Raw eigenvalues divided by `volume`; product is approximately `1`. |
| `raw_eigenvalues` | Positive eigenvalues sorted descending. |

### `TrainingReport`

The trainer returns:

| Field | Meaning |
| --- | --- |
| `q` | Final Q matrix. |
| `policy` | Greedy action index for each state. |
| `iterations` | Number of iterations actually run. |
| `converged` | Whether both convergence thresholds were reached. |
| `final_q_delta` | Final squared Frobenius Q delta. |
| `final_eigen_delta` | Final maximum absolute eigen-volume delta. |
| `log_likelihood_history` | TMIX log likelihood per iteration. |

## EigenMIX Update Mechanics

The one-step update is implemented by `eigenmix_update_one`.

For a transition `(state, action, next_state, reward)`:

1. Transform Q matrices into score space:

```text
score(Q) = diag(normalized_eigenvalues) * eigenvectors^T * Q
```

2. Select the best next action over valid actions using:

```text
(1 - target_mix_prev) * score(q_t) + target_mix_prev * score(q_prev)
```

3. Transform Q matrices into value space:

```text
value(Q) = volume * eigenvectors * Q
```

4. Blend current and previous next values:

```text
mixed_next = (1 - target_mix_prev) * value(q_t) + target_mix_prev * value(q_prev)
```

5. Use a conservative next value:

```text
clipped_next = min(mixed_next, value(q_t), value(q_prev))
```

6. Build the target:

```text
target = reward - step_penalty + gamma * clipped_next
```

7. Compute the TD error and optionally clamp it to `[-td_clip, td_clip]`.
8. Update the selected Q entry with `alpha`.
9. Apply covariance-aware regularization.
10. Add momentum:

```text
q_next = q_regularized + beta * (q_t - q_prev)
```

## Regularization

The regularizer uses trace terms based on:

```text
trace(Q^T * Sigma^-1 * Q)
```

The primary closed-form update solves:

```text
(Sigma + lambda_reg * I) * X = Sigma * Q
```

For compatible transposed shapes, the implementation solves the transposed system and transposes the result back.

## Validation And Errors

Most public APIs return:

```rust
pub type Result<T> = std::result::Result<T, EigenMixError>;
```

Error variants:

| Error | Typical cause |
| --- | --- |
| `InvalidConfig` | Hyperparameter outside valid bounds. |
| `DimensionMismatch` | Matrix or vector shape mismatch. |
| `InvalidActionMask` | Empty, ragged, or all-false action-mask row. |
| `NonFiniteInput` | `NaN`, `+inf`, or `-inf` input. |
| `NonPositiveDefinite` | Covariance is not symmetric positive definite. |
| `SingularMatrix` | Reserved for singular linear systems. |
| `InvalidProbability` | Invalid mixture weights, responsibilities, or degrees of freedom. |
| `EmptyActionSet` | No valid action exists for a state. |
| `ConvergenceFailure` | Reserved for explicit convergence failure workflows. |

## Tests

Run all tests:

```bash
cargo test
```

The test suite covers:

- configuration validation;
- action-mask validation;
- greedy action tie breaking;
- standard Q-learning update checks;
- SPD matrix validation;
- Mahalanobis distance and trace penalties;
- TMIX responsibility normalization and covariance updates;
- covariance eigendecomposition and reconstruction;
- regularized Q updates;
- trainer convergence on a zero-reward identity-transition problem;
- deterministic repeated runs.

## Benchmarks

Run the Criterion benchmark:

```bash
cargo bench --features bench
```

Compile the benchmark without running it:

```bash
cargo bench --features bench --no-run
```

## Cargo Features

| Feature | Purpose |
| --- | --- |
| `default` | Enables `std`. |
| `std` | Standard library feature flag. |
| `serde` | Enables serialization/deserialization for supported public types and `nalgebra` serde support. |
| `bench` | Enables the optional `criterion` dependency for benchmarks. |
| `parallel` | Enables the optional `rayon` dependency. The current trainer remains deterministic and serial. |
| `proptest-heavy` | Enables optional `proptest` dependency for heavier property tests. |

## Limitations

- The trainer is tabular and deterministic.
- Training sweeps all valid state-action pairs instead of sampling episodes.
- Exploration policies such as epsilon-greedy are not implemented in the trainer.
- Transition dynamics are supplied by user code.
- Rewards are supplied by user code.
- Observations must have one row per state.
- Covariance operations require symmetric positive definite matrices.
- `lambda_pd` should be kept positive for numerically fragile observation sets.

## Development Commands

```bash
cargo fmt
cargo test
cargo run --example small_grid
cargo bench --features bench --no-run
```

Generate API documentation:

```bash
cargo doc --open
```
