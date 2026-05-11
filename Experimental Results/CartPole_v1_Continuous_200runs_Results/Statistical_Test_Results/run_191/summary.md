# Statistical Summary: run_191.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16098e-07 | 2.06439e-06 | yes | NA | 67511.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337487 | 1 | no | 0.277089 | 67511.4 | Computed successfully. Mean diff=67511.4, median diff=0.290723. 95% bootstrap CI for mean diff: [-318.386, 202786]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67511.4 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67511.4 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.527147 | 1 | no | NA | 67511.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67511.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19129e-07 | 2.06439e-06 | yes | NA | 49429.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338477 | 1 | no | 0.276498 | 49429.2 | Computed successfully. Mean diff=49429.2, median diff=-0.155287. 95% bootstrap CI for mean diff: [-396.42, 148712]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | -0.164835 | 49429.2 | Computed successfully. |
| TPN | sign_test | 0.266846 | 1 | no | -0.384615 | 49429.2 | Wins=4, losses=9, ties=0. |
| TPN | permutation_test | 0.770623 | 1 | no | NA | 49429.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 49429.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16588e-07 | 2.06439e-06 | yes | NA | 64139.9 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337605 | 1 | no | 0.277018 | 64139.9 | Computed successfully. Mean diff=64139.9, median diff=-0.0176912. 95% bootstrap CI for mean diff: [-329.739, 192698]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 64139.9 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 64139.9 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534447 | 1 | no | NA | 64139.9 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64139.9 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18736e-07 | 2.06439e-06 | yes | NA | 52249.5 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338325 | 1 | no | 0.276589 | 52249.5 | Computed successfully. Mean diff=52249.5, median diff=-0.116283. 95% bootstrap CI for mean diff: [-386.672, 157157]. |
| HetUp-QL | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 52249.5 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 52249.5 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.720428 | 1 | no | NA | 52249.5 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 52249.5 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.152 | 0.0105565 | yes | Computed successfully. |
| repeated_measures_anova | 0.997367 | 0.418209 | no | Computed successfully. |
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
