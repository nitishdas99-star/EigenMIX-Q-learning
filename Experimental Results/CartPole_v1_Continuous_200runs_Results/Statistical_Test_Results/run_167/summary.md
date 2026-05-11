# Statistical Summary: run_167.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.1608e-07 | 2.06075e-06 | yes | NA | 67841.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337477 | 1 | no | 0.277095 | 67841.4 | Computed successfully. Mean diff=67841.4, median diff=0.440387. 95% bootstrap CI for mean diff: [-317.308, 203774]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67841.4 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67841.4 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.525347 | 1 | no | NA | 67841.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67841.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.15187e-07 | 2.06075e-06 | yes | NA | 54755.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338028 | 1 | no | 0.276766 | 54755.5 | Computed successfully. Mean diff=54755.5, median diff=-0.00277155. 95% bootstrap CI for mean diff: [-289.289, 164587]. |
| TPN | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 54755.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 54755.5 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.780222 | 1 | no | NA | 54755.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54755.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.15218e-07 | 2.06075e-06 | yes | NA | 65734.8 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33745 | 1 | no | 0.277111 | 65734.8 | Computed successfully. Mean diff=65734.8, median diff=-0.100093. 95% bootstrap CI for mean diff: [-277.06, 197429]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 65734.8 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 65734.8 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534447 | 1 | no | NA | 65734.8 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65734.8 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.15745e-07 | 2.06075e-06 | yes | NA | 56447.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337916 | 1 | no | 0.276833 | 56447.4 | Computed successfully. Mean diff=56447.4, median diff=0.00850097. 95% bootstrap CI for mean diff: [-291.192, 169650]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 56447.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 56447.4 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.711829 | 1 | no | NA | 56447.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56447.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 6.33846 | 0.175257 | no | Computed successfully. |
| repeated_measures_anova | 0.997702 | 0.418035 | no | Computed successfully. |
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
