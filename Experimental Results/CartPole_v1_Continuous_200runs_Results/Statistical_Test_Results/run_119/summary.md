# Statistical Summary: run_119.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.2012e-07 | 2.08048e-06 | yes | NA | 44556.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.33676 | 1 | no | 0.277523 | 44556.7 | Computed successfully. Mean diff=44556.7, median diff=0.690939. 95% bootstrap CI for mean diff: [-160.286, 133710]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44556.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44556.7 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422458 | 1 | no | NA | 44556.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44556.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.30456e-07 | 2.08048e-06 | yes | NA | 25667.4 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33794 | 1 | no | 0.276818 | 25667.4 | Computed successfully. Mean diff=25667.4, median diff=0.153059. 95% bootstrap CI for mean diff: [-222.879, 77191.1]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 25667.4 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 25667.4 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.60254 | 1 | no | NA | 25667.4 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 25667.4 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.2265e-07 | 2.08048e-06 | yes | NA | 41049.8 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337013 | 1 | no | 0.277372 | 41049.8 | Computed successfully. Mean diff=41049.8, median diff=0.0634096. 95% bootstrap CI for mean diff: [-200.577, 123246]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 41049.8 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41049.8 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.50075 | 1 | no | NA | 41049.8 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41049.8 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.29284e-07 | 2.08048e-06 | yes | NA | 28742.8 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33779 | 1 | no | 0.276908 | 28742.8 | Computed successfully. Mean diff=28742.8, median diff=0.199526. 95% bootstrap CI for mean diff: [-230.069, 86416.2]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 28742.8 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 28742.8 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.586241 | 1 | no | NA | 28742.8 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28742.8 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.3231 | 0.0231633 | yes | Computed successfully. |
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
