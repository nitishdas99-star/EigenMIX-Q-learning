# Statistical Summary: run_028.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.19995e-07 | 2.07998e-06 | yes | NA | 44814.2 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336764 | 1 | no | 0.27752 | 44814.2 | Computed successfully. Mean diff=44814.2, median diff=0.531024. 95% bootstrap CI for mean diff: [-160.185, 134482]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44814.2 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44814.2 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422258 | 1 | no | NA | 44814.2 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44814.2 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.26217e-07 | 2.07998e-06 | yes | NA | 29200 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337968 | 1 | no | 0.276802 | 29200 | Computed successfully. Mean diff=29200, median diff=0.245615. 95% bootstrap CI for mean diff: [-225.919, 87803]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 29200 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 29200 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.621438 | 1 | no | NA | 29200 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 29200 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21146e-07 | 2.07998e-06 | yes | NA | 41170 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336887 | 1 | no | 0.277447 | 41170 | Computed successfully. Mean diff=41170, median diff=-0.0254074. 95% bootstrap CI for mean diff: [-170.629, 123573]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 41170 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41170 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.463154 | 1 | no | NA | 41170 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41170 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27061e-07 | 2.07998e-06 | yes | NA | 29116.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337832 | 1 | no | 0.276883 | 29116.9 | Computed successfully. Mean diff=29116.9, median diff=0.242377. 95% bootstrap CI for mean diff: [-221.697, 87539.9]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 29116.9 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 29116.9 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.593641 | 1 | no | NA | 29116.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 29116.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 7.808 | 0.0988701 | no | Computed successfully. |
| repeated_measures_anova | 1.00094 | 0.416351 | no | Computed successfully. |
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
