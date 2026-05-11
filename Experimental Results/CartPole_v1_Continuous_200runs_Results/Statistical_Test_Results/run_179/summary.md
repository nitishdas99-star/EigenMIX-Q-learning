# Statistical Summary: run_179.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20037e-07 | 2.08015e-06 | yes | NA | 44740.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336763 | 1 | no | 0.277521 | 44740.4 | Computed successfully. Mean diff=44740.4, median diff=0.580562. 95% bootstrap CI for mean diff: [-160.554, 134261]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44740.4 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44740.4 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.422158 | 1 | no | NA | 44740.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44740.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28919e-07 | 2.08015e-06 | yes | NA | 26819 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338054 | 1 | no | 0.27675 | 26819 | Computed successfully. Mean diff=26819, median diff=0.0941052. 95% bootstrap CI for mean diff: [-228.841, 80663]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 26819 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 26819 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.625637 | 1 | no | NA | 26819 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 26819 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21158e-07 | 2.08015e-06 | yes | NA | 41337.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336882 | 1 | no | 0.27745 | 41337.3 | Computed successfully. Mean diff=41337.3, median diff=0.0767945. 95% bootstrap CI for mean diff: [-171.128, 124076]. |
| NASH-QL | wilcoxon_signed_rank | 0.541748 | 1 | no | 0.208791 | 41337.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41337.3 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.462154 | 1 | no | NA | 41337.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41337.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.26199e-07 | 2.08015e-06 | yes | NA | 31565.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337671 | 1 | no | 0.276979 | 31565.3 | Computed successfully. Mean diff=31565.3, median diff=-0.0119244. 95% bootstrap CI for mean diff: [-218.145, 94873.1]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 31565.3 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 31565.3 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.594241 | 1 | no | NA | 31565.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31565.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 5.408 | 0.247935 | no | Computed successfully. |
| repeated_measures_anova | 1.001 | 0.416318 | no | Computed successfully. |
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
