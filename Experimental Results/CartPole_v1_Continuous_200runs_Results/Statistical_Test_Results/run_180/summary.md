# Statistical Summary: run_180.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16097e-07 | 2.06439e-06 | yes | NA | 67280 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337505 | 1 | no | 0.277078 | 67280 | Computed successfully. Mean diff=67280, median diff=0.661677. 95% bootstrap CI for mean diff: [-320.698, 202095]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 67280 | Computed successfully. |
| EAC-TD3 | sign_test | 0.266846 | 1 | no | 0.384615 | 67280 | Wins=9, losses=4, ties=0. |
| EAC-TD3 | permutation_test | 0.527647 | 1 | no | NA | 67280 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67280 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19694e-07 | 2.06439e-06 | yes | NA | 47666.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338543 | 1 | no | 0.276459 | 47666.5 | Computed successfully. Mean diff=47666.5, median diff=0.0697354. 95% bootstrap CI for mean diff: [-398.272, 143426]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 47666.5 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 47666.5 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.762824 | 1 | no | NA | 47666.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47666.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16361e-07 | 2.06439e-06 | yes | NA | 65076.8 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337605 | 1 | no | 0.277018 | 65076.8 | Computed successfully. Mean diff=65076.8, median diff=0.0916422. 95% bootstrap CI for mean diff: [-331.891, 195509]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 65076.8 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 65076.8 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.532347 | 1 | no | NA | 65076.8 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65076.8 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18853e-07 | 2.06439e-06 | yes | NA | 51450.5 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338326 | 1 | no | 0.276589 | 51450.5 | Computed successfully. Mean diff=51450.5, median diff=0.0624467. 95% bootstrap CI for mean diff: [-387.153, 154755]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 51450.5 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 51450.5 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.70353 | 1 | no | NA | 51450.5 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 51450.5 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.0615 | 0.0168995 | yes | Computed successfully. |
| repeated_measures_anova | 0.997443 | 0.41817 | no | Computed successfully. |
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
