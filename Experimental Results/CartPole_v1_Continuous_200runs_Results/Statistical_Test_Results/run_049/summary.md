# Statistical Summary: run_049.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16126e-07 | 2.0645e-06 | yes | NA | 67196.1 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.3375 | 1 | no | 0.277081 | 67196.1 | Computed successfully. Mean diff=67196.1, median diff=0.585101. 95% bootstrap CI for mean diff: [-319.802, 201842]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67196.1 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67196.1 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.528447 | 1 | no | NA | 67196.1 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67196.1 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19412e-07 | 2.0645e-06 | yes | NA | 47555.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338587 | 1 | no | 0.276433 | 47555.5 | Computed successfully. Mean diff=47555.5, median diff=-1.568. 95% bootstrap CI for mean diff: [-401.868, 143101]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 47555.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 47555.5 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.813819 | 1 | no | NA | 47555.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47555.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16234e-07 | 2.0645e-06 | yes | NA | 65714.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337607 | 1 | no | 0.277017 | 65714.3 | Computed successfully. Mean diff=65714.3, median diff=0.0532628. 95% bootstrap CI for mean diff: [-332.603, 197425]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 65714.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 65714.3 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.533647 | 1 | no | NA | 65714.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65714.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19423e-07 | 2.0645e-06 | yes | NA | 50085.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338448 | 1 | no | 0.276516 | 50085.3 | Computed successfully. Mean diff=50085.3, median diff=0.091488. 95% bootstrap CI for mean diff: [-393.058, 150680]. |
| HetUp-QL | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 50085.3 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 50085.3 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.759424 | 1 | no | NA | 50085.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50085.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 6.912 | 0.140612 | no | Computed successfully. |
| repeated_measures_anova | 0.997475 | 0.418153 | no | Computed successfully. |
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
