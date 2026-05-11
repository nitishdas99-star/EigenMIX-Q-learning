# Statistical Summary: run_027.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20242e-07 | 2.08097e-06 | yes | NA | 44240.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336753 | 1 | no | 0.277527 | 44240.5 | Computed successfully. Mean diff=44240.5, median diff=0.715427. 95% bootstrap CI for mean diff: [-159.74, 132760]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44240.5 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44240.5 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.425057 | 1 | no | NA | 44240.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44240.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.25806e-07 | 2.08097e-06 | yes | NA | 31042.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337812 | 1 | no | 0.276895 | 31042.3 | Computed successfully. Mean diff=31042.3, median diff=0.402301. 95% bootstrap CI for mean diff: [-223.623, 93320.4]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 31042.3 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 31042.3 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.60244 | 1 | no | NA | 31042.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 31042.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21202e-07 | 2.08097e-06 | yes | NA | 41257.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336852 | 1 | no | 0.277468 | 41257.5 | Computed successfully. Mean diff=41257.5, median diff=0.228223. 95% bootstrap CI for mean diff: [-168.526, 123830]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 41257.5 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41257.5 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.445555 | 1 | no | NA | 41257.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41257.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.26738e-07 | 2.08097e-06 | yes | NA | 30325.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337547 | 1 | no | 0.277053 | 30325.3 | Computed successfully. Mean diff=30325.3, median diff=0.227546. 95% bootstrap CI for mean diff: [-207.3, 91132.7]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 30325.3 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 30325.3 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.577542 | 1 | no | NA | 30325.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 30325.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.944 | 0.0272006 | yes | Computed successfully. |
| repeated_measures_anova | 1.00083 | 0.416409 | no | Computed successfully. |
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
