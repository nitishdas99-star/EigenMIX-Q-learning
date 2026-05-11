# Statistical Summary: run_196.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20102e-07 | 2.08041e-06 | yes | NA | 44538.9 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.33677 | 1 | no | 0.277517 | 44538.9 | Computed successfully. Mean diff=44538.9, median diff=0.620955. 95% bootstrap CI for mean diff: [-160.92, 133658]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44538.9 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44538.9 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.428857 | 1 | no | NA | 44538.9 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44538.9 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.2536e-07 | 2.08041e-06 | yes | NA | 31276.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337734 | 1 | no | 0.276941 | 31276.3 | Computed successfully. Mean diff=31276.3, median diff=0.227449. 95% bootstrap CI for mean diff: [-217.222, 94009]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 31276.3 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 31276.3 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.60034 | 1 | no | NA | 31276.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 31276.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20938e-07 | 2.08041e-06 | yes | NA | 42039.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336877 | 1 | no | 0.277453 | 42039.6 | Computed successfully. Mean diff=42039.6, median diff=0.0578627. 95% bootstrap CI for mean diff: [-170.826, 126181]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 42039.6 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 42039.6 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.461654 | 1 | no | NA | 42039.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42039.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27015e-07 | 2.08041e-06 | yes | NA | 30337.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337673 | 1 | no | 0.276978 | 30337.3 | Computed successfully. Mean diff=30337.3, median diff=0.115318. 95% bootstrap CI for mean diff: [-216.169, 91186.7]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 30337.3 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 30337.3 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.585841 | 1 | no | NA | 30337.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 30337.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.344 | 0.0530533 | no | Computed successfully. |
| repeated_measures_anova | 1.00077 | 0.416437 | no | Computed successfully. |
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
