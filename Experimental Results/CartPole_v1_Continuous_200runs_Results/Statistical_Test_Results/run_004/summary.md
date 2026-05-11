# Statistical Summary: run_004.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16104e-07 | 2.06048e-06 | yes | NA | 67631.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337477 | 1 | no | 0.277095 | 67631.4 | Computed successfully. Mean diff=67631.4, median diff=0.293238. 95% bootstrap CI for mean diff: [-316.999, 203144]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67631.4 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67631.4 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.521648 | 1 | no | NA | 67631.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67631.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17225e-07 | 2.06048e-06 | yes | NA | 50568.9 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338257 | 1 | no | 0.276629 | 50568.9 | Computed successfully. Mean diff=50568.9, median diff=-0.117188. 95% bootstrap CI for mean diff: [-337.691, 152074]. |
| TPN | wilcoxon_signed_rank | 0.946045 | 1 | no | -0.032967 | 50568.9 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 50568.9 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.790221 | 1 | no | NA | 50568.9 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 50568.9 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.15119e-07 | 2.06048e-06 | yes | NA | 64962.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33742 | 1 | no | 0.277128 | 64962.5 | Computed successfully. Mean diff=64962.5, median diff=-0.169439. 95% bootstrap CI for mean diff: [-264.967, 195099]. |
| NASH-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 64962.5 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 64962.5 | Wins=5, losses=8, ties=0. |
| NASH-QL | permutation_test | 0.534747 | 1 | no | NA | 64962.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64962.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.15211e-07 | 2.06048e-06 | yes | NA | 56311.6 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337811 | 1 | no | 0.276895 | 56311.6 | Computed successfully. Mean diff=56311.6, median diff=-0.0380102. 95% bootstrap CI for mean diff: [-266.802, 169211]. |
| HetUp-QL | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 56311.6 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 56311.6 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.686831 | 1 | no | NA | 56311.6 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56311.6 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.10769 | 0.0584633 | no | Computed successfully. |
| repeated_measures_anova | 0.997873 | 0.417946 | no | Computed successfully. |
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
