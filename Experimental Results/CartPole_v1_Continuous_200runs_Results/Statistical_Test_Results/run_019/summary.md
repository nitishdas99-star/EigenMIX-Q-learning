# Statistical Summary: run_019.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16053e-07 | 2.06421e-06 | yes | NA | 67529.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337502 | 1 | no | 0.27708 | 67529.8 | Computed successfully. Mean diff=67529.8, median diff=0.345689. 95% bootstrap CI for mean diff: [-320.697, 202844]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 67529.8 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67529.8 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.524448 | 1 | no | NA | 67529.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67529.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18688e-07 | 2.06421e-06 | yes | NA | 49608.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33849 | 1 | no | 0.276491 | 49608.6 | Computed successfully. Mean diff=49608.6, median diff=0.0710266. 95% bootstrap CI for mean diff: [-399.861, 149253]. |
| TPN | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 49608.6 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 49608.6 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.767423 | 1 | no | NA | 49608.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 49608.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16408e-07 | 2.06421e-06 | yes | NA | 64664.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337619 | 1 | no | 0.27701 | 64664.3 | Computed successfully. Mean diff=64664.3, median diff=0.0439013. 95% bootstrap CI for mean diff: [-333.039, 194274]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 64664.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 64664.3 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.532147 | 1 | no | NA | 64664.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64664.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18006e-07 | 2.06421e-06 | yes | NA | 55103.6 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338322 | 1 | no | 0.276591 | 55103.6 | Computed successfully. Mean diff=55103.6, median diff=0.0819092. 95% bootstrap CI for mean diff: [-393.689, 165735]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 55103.6 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 55103.6 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.759124 | 1 | no | NA | 55103.6 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 55103.6 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.1538 | 0.0379144 | yes | Computed successfully. |
| repeated_measures_anova | 0.997207 | 0.418293 | no | Computed successfully. |
| chi_square_contingency | NA | NA | no | Skipped: data appears continuous (non-integer metric values). |
| two_proportion_z_test | NA | NA | no | Skipped: denominator information not provided in metric-style CSV. |

## Data Quality

- Missing technique cells: `0`
- Non-numeric technique cells: `0`
- Rows dropped per comparison:
  - `EAC-TD3`: `0`
  - `TPN`: `0`
  - `NASH-QL`: `0`
  - `HetUp-QL`: `0`
