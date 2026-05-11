# Statistical Summary: run_040.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16141e-07 | 2.06456e-06 | yes | NA | 67196.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337494 | 1 | no | 0.277084 | 67196.8 | Computed successfully. Mean diff=67196.8, median diff=0.626957. 95% bootstrap CI for mean diff: [-319.143, 201843]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67196.8 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67196.8 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.529147 | 1 | no | NA | 67196.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67196.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17851e-07 | 2.06456e-06 | yes | NA | 53112.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338419 | 1 | no | 0.276533 | 53112.7 | Computed successfully. Mean diff=53112.7, median diff=-1.568. 95% bootstrap CI for mean diff: [-401.708, 159772]. |
| TPN | wilcoxon_signed_rank | 0.454834 | 1 | no | -0.252747 | 53112.7 | Computed successfully. |
| TPN | sign_test | 0.266846 | 1 | no | -0.384615 | 53112.7 | Wins=4, losses=9, ties=0. |
| TPN | permutation_test | 0.814819 | 1 | no | NA | 53112.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 53112.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.1623e-07 | 2.06456e-06 | yes | NA | 65714.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337599 | 1 | no | 0.277022 | 65714.4 | Computed successfully. Mean diff=65714.4, median diff=7.19327e-05. 95% bootstrap CI for mean diff: [-331.223, 197423]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 65714.4 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 65714.4 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.532347 | 1 | no | NA | 65714.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65714.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19026e-07 | 2.06456e-06 | yes | NA | 50149.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338347 | 1 | no | 0.276576 | 50149.4 | Computed successfully. Mean diff=50149.4, median diff=-0.05187. 95% bootstrap CI for mean diff: [-387.959, 150850]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 50149.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 50149.4 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.674833 | 1 | no | NA | 50149.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50149.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 15.712 | 0.003431 | yes | Computed successfully. |
| repeated_measures_anova | 0.99731 | 0.418239 | no | Computed successfully. |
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
