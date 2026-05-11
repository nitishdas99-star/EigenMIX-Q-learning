# Statistical Summary: run_002.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16051e-07 | 2.0642e-06 | yes | NA | 67837.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337479 | 1 | no | 0.277094 | 67837.8 | Computed successfully. Mean diff=67837.8, median diff=0.418404. 95% bootstrap CI for mean diff: [-318.192, 203763]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67837.8 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67837.8 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.517348 | 1 | no | NA | 67837.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67837.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17702e-07 | 2.0642e-06 | yes | NA | 54188.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338338 | 1 | no | 0.276582 | 54188.3 | Computed successfully. Mean diff=54188.3, median diff=-0.0911755. 95% bootstrap CI for mean diff: [-395.401, 162986]. |
| TPN | wilcoxon_signed_rank | 1 | 1 | no | -0.010989 | 54188.3 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 54188.3 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.761224 | 1 | no | NA | 54188.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54188.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16301e-07 | 2.0642e-06 | yes | NA | 65659 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337576 | 1 | no | 0.277035 | 65659 | Computed successfully. Mean diff=65659, median diff=-0.00123221. 95% bootstrap CI for mean diff: [-328.204, 197250]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 65659 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 65659 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534347 | 1 | no | NA | 65659 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65659 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18327e-07 | 2.0642e-06 | yes | NA | 53942.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338253 | 1 | no | 0.276632 | 53942.1 | Computed successfully. Mean diff=53942.1, median diff=-0.0492299. 95% bootstrap CI for mean diff: [-384.876, 162228]. |
| HetUp-QL | wilcoxon_signed_rank | 1 | 1 | no | 0.010989 | 53942.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 53942.1 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.69823 | 1 | no | NA | 53942.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 53942.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.6462 | 0.0308422 | yes | Computed successfully. |
| repeated_measures_anova | 0.997286 | 0.418252 | no | Computed successfully. |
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
