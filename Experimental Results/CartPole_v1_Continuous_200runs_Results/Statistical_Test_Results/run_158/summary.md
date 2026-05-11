# Statistical Summary: run_158.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20253e-07 | 2.08101e-06 | yes | NA | 44256.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336745 | 1 | no | 0.277532 | 44256.6 | Computed successfully. Mean diff=44256.6, median diff=0.576013. 95% bootstrap CI for mean diff: [-159.064, 132807]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44256.6 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44256.6 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.422658 | 1 | no | NA | 44256.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44256.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.25744e-07 | 2.08101e-06 | yes | NA | 31269.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337824 | 1 | no | 0.276888 | 31269.1 | Computed successfully. Mean diff=31269.1, median diff=0.139766. 95% bootstrap CI for mean diff: [-224.388, 94003.3]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 31269.1 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 31269.1 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.60284 | 1 | no | NA | 31269.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 31269.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20854e-07 | 2.08101e-06 | yes | NA | 42199.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336842 | 1 | no | 0.277474 | 42199.3 | Computed successfully. Mean diff=42199.3, median diff=0.0823902. 95% bootstrap CI for mean diff: [-167.86, 126654]. |
| NASH-QL | wilcoxon_signed_rank | 0.541748 | 1 | no | 0.208791 | 42199.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 42199.3 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.446455 | 1 | no | NA | 42199.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42199.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.26395e-07 | 2.08101e-06 | yes | NA | 31050.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337538 | 1 | no | 0.277058 | 31050.7 | Computed successfully. Mean diff=31050.7, median diff=-0.0787997. 95% bootstrap CI for mean diff: [-208.572, 93309]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 31050.7 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 31050.7 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.578242 | 1 | no | NA | 31050.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31050.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.6 | 0.0477325 | yes | Computed successfully. |
| repeated_measures_anova | 1.00085 | 0.416399 | no | Computed successfully. |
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
