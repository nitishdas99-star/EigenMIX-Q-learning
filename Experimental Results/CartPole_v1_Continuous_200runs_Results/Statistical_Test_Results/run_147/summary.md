# Statistical Summary: run_147.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20106e-07 | 2.08042e-06 | yes | NA | 44516.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336764 | 1 | no | 0.27752 | 44516.7 | Computed successfully. Mean diff=44516.7, median diff=0.669806. 95% bootstrap CI for mean diff: [-160.284, 133590]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44516.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44516.7 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422458 | 1 | no | NA | 44516.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44516.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.29958e-07 | 2.08042e-06 | yes | NA | 26503 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33801 | 1 | no | 0.276777 | 26503 | Computed successfully. Mean diff=26503, median diff=0.187209. 95% bootstrap CI for mean diff: [-228.606, 79710.4]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 26503 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 26503 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.610239 | 1 | no | NA | 26503 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 26503 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20654e-07 | 2.08042e-06 | yes | NA | 42528.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336871 | 1 | no | 0.277456 | 42528.1 | Computed successfully. Mean diff=42528.1, median diff=0.0244595. 95% bootstrap CI for mean diff: [-170.219, 127644]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 42528.1 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 42528.1 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.461454 | 1 | no | NA | 42528.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42528.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27874e-07 | 2.08042e-06 | yes | NA | 28883.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337723 | 1 | no | 0.276948 | 28883.3 | Computed successfully. Mean diff=28883.3, median diff=0.127501. 95% bootstrap CI for mean diff: [-215.841, 86824.7]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 28883.3 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 28883.3 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.585841 | 1 | no | NA | 28883.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28883.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.912 | 0.027571 | yes | Computed successfully. |
| repeated_measures_anova | 1.00119 | 0.416219 | no | Computed successfully. |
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
