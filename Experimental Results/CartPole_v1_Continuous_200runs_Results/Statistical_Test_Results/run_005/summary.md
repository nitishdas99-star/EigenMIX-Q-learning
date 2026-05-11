# Statistical Summary: run_005.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16068e-07 | 2.06427e-06 | yes | NA | 67751.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337482 | 1 | no | 0.277092 | 67751.5 | Computed successfully. Mean diff=67751.5, median diff=0.621107. 95% bootstrap CI for mean diff: [-317.594, 203506]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 67751.5 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67751.5 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.529747 | 1 | no | NA | 67751.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67751.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19317e-07 | 2.06427e-06 | yes | NA | 48701.4 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338566 | 1 | no | 0.276446 | 48701.4 | Computed successfully. Mean diff=48701.4, median diff=-1.56798. 95% bootstrap CI for mean diff: [-401.816, 146542]. |
| TPN | wilcoxon_signed_rank | 0.497314 | 1 | no | -0.230769 | 48701.4 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 48701.4 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.814519 | 1 | no | NA | 48701.4 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 48701.4 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16518e-07 | 2.06427e-06 | yes | NA | 64216.8 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337599 | 1 | no | 0.277022 | 64216.8 | Computed successfully. Mean diff=64216.8, median diff=0.0886503. 95% bootstrap CI for mean diff: [-329.256, 192928]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 64216.8 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 64216.8 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.533147 | 1 | no | NA | 64216.8 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64216.8 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17923e-07 | 2.06427e-06 | yes | NA | 54496.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338239 | 1 | no | 0.27664 | 54496.9 | Computed successfully. Mean diff=54496.9, median diff=0.124163. 95% bootstrap CI for mean diff: [-387.097, 163893]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 54496.9 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 54496.9 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.672533 | 1 | no | NA | 54496.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 54496.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.6 | 0.00868745 | yes | Computed successfully. |
| repeated_measures_anova | 0.99738 | 0.418203 | no | Computed successfully. |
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
