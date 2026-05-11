# Statistical Summary: run_151.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20119e-07 | 2.08048e-06 | yes | NA | 44510.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336763 | 1 | no | 0.277521 | 44510.6 | Computed successfully. Mean diff=44510.6, median diff=0.412967. 95% bootstrap CI for mean diff: [-160.305, 133572]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44510.6 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44510.6 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.423758 | 1 | no | NA | 44510.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44510.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.29322e-07 | 2.08048e-06 | yes | NA | 29416.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338045 | 1 | no | 0.276756 | 29416.6 | Computed successfully. Mean diff=29416.6, median diff=-0.0914734. 95% bootstrap CI for mean diff: [-259.053, 88479]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 29416.6 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 29416.6 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.60094 | 1 | no | NA | 29416.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 29416.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21371e-07 | 2.08048e-06 | yes | NA | 41708.2 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336896 | 1 | no | 0.277441 | 41708.2 | Computed successfully. Mean diff=41708.2, median diff=0.0224511. 95% bootstrap CI for mean diff: [-177.37, 125192]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 41708.2 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41708.2 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.469853 | 1 | no | NA | 41708.2 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41708.2 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.31977e-07 | 2.08048e-06 | yes | NA | 30367 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338225 | 1 | no | 0.276649 | 30367 | Computed successfully. Mean diff=30367, median diff=0.011421. 95% bootstrap CI for mean diff: [-307.912, 91375.7]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 30367 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 30367 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.586341 | 1 | no | NA | 30367 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 30367 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.1231 | 0.0164591 | yes | Computed successfully. |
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
