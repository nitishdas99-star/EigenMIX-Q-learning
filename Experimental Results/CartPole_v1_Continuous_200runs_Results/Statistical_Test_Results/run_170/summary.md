# Statistical Summary: run_170.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16079e-07 | 2.05941e-06 | yes | NA | 67841.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337475 | 1 | no | 0.277096 | 67841.6 | Computed successfully. Mean diff=67841.6, median diff=0.55936. 95% bootstrap CI for mean diff: [-317.446, 203774]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67841.6 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67841.6 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.520748 | 1 | no | NA | 67841.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67841.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.1792e-07 | 2.05941e-06 | yes | NA | 54736.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338207 | 1 | no | 0.276659 | 54736.1 | Computed successfully. Mean diff=54736.1, median diff=0.16975. 95% bootstrap CI for mean diff: [-378.855, 164602]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 54736.1 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 54736.1 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.683232 | 1 | no | NA | 54736.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54736.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.15806e-07 | 2.05941e-06 | yes | NA | 65726 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337518 | 1 | no | 0.27707 | 65726 | Computed successfully. Mean diff=65726, median diff=0.0492727. 95% bootstrap CI for mean diff: [-303.823, 197428]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 65726 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 65726 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.533147 | 1 | no | NA | 65726 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65726 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.14853e-07 | 2.05941e-06 | yes | NA | 56468.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337726 | 1 | no | 0.276946 | 56468.7 | Computed successfully. Mean diff=56468.7, median diff=-0.10504. 95% bootstrap CI for mean diff: [-250.715, 169659]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 56468.7 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 56468.7 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.656334 | 1 | no | NA | 56468.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56468.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 6.95385 | 0.138347 | no | Computed successfully. |
| repeated_measures_anova | 0.997635 | 0.41807 | no | Computed successfully. |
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
