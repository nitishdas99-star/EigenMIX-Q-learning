# Statistical Summary: run_134.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16125e-07 | 2.0645e-06 | yes | NA | 67526.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337477 | 1 | no | 0.277095 | 67526.4 | Computed successfully. Mean diff=67526.4, median diff=0.412116. 95% bootstrap CI for mean diff: [-317.08, 202829]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 67526.4 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67526.4 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.520748 | 1 | no | NA | 67526.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67526.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.1914e-07 | 2.0645e-06 | yes | NA | 49060 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338474 | 1 | no | 0.2765 | 49060 | Computed successfully. Mean diff=49060, median diff=-0.102643. 95% bootstrap CI for mean diff: [-395.966, 147602]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | -0.0769231 | 49060 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 49060 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.765423 | 1 | no | NA | 49060 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 49060 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16277e-07 | 2.0645e-06 | yes | NA | 65599 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33758 | 1 | no | 0.277033 | 65599 | Computed successfully. Mean diff=65599, median diff=0.111739. 95% bootstrap CI for mean diff: [-327.867, 197072]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 65599 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 65599 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.533647 | 1 | no | NA | 65599 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65599 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18897e-07 | 2.0645e-06 | yes | NA | 51823.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338267 | 1 | no | 0.276624 | 51823.1 | Computed successfully. Mean diff=51823.1, median diff=-0.0811353. 95% bootstrap CI for mean diff: [-383.232, 155864]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 51823.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 51823.1 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.664334 | 1 | no | NA | 51823.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 51823.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.72308 | 0.0453599 | yes | Computed successfully. |
| repeated_measures_anova | 0.99752 | 0.418129 | no | Computed successfully. |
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
