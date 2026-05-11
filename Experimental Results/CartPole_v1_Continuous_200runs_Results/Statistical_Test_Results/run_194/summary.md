# Statistical Summary: run_194.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16126e-07 | 2.06178e-06 | yes | NA | 67244.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337498 | 1 | no | 0.277082 | 67244.7 | Computed successfully. Mean diff=67244.7, median diff=0.582955. 95% bootstrap CI for mean diff: [-320.488, 201988]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 67244.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67244.7 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.516048 | 1 | no | NA | 67244.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67244.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.16588e-07 | 2.06178e-06 | yes | NA | 48562.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338122 | 1 | no | 0.27671 | 48562.6 | Computed successfully. Mean diff=48562.6, median diff=0.228546. 95% bootstrap CI for mean diff: [-288.192, 146003]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 48562.6 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 48562.6 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.756124 | 1 | no | NA | 48562.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 48562.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.15444e-07 | 2.06178e-06 | yes | NA | 65002 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337485 | 1 | no | 0.27709 | 65002 | Computed successfully. Mean diff=65002, median diff=0.0813403. 95% bootstrap CI for mean diff: [-287.068, 195239]. |
| NASH-QL | wilcoxon_signed_rank | 0.273438 | 0.975586 | no | 0.362637 | 65002 | Computed successfully. |
| NASH-QL | sign_test | 0.266846 | 1 | no | 0.384615 | 65002 | Wins=9, losses=4, ties=0. |
| NASH-QL | permutation_test | 0.529247 | 1 | no | NA | 65002 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65002 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.16039e-07 | 2.06178e-06 | yes | NA | 54943.5 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337906 | 1 | no | 0.276839 | 54943.5 | Computed successfully. Mean diff=54943.5, median diff=0.12355. 95% bootstrap CI for mean diff: [-294.428, 165133]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 54943.5 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 54943.5 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.669733 | 1 | no | NA | 54943.5 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 54943.5 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 6.03077 | 0.196862 | no | Computed successfully. |
| repeated_measures_anova | 0.997778 | 0.417995 | no | Computed successfully. |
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
