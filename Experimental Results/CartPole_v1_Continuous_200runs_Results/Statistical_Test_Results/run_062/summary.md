# Statistical Summary: run_062.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16105e-07 | 2.06442e-06 | yes | NA | 67195.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337505 | 1 | no | 0.277078 | 67195.3 | Computed successfully. Mean diff=67195.3, median diff=0.511179. 95% bootstrap CI for mean diff: [-320.489, 201840]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 67195.3 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67195.3 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.529747 | 1 | no | NA | 67195.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67195.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19623e-07 | 2.06442e-06 | yes | NA | 47550.4 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338641 | 1 | no | 0.276401 | 47550.4 | Computed successfully. Mean diff=47550.4, median diff=-1.568. 95% bootstrap CI for mean diff: [-403.646, 143097]. |
| TPN | wilcoxon_signed_rank | 0.454834 | 1 | no | -0.252747 | 47550.4 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 47550.4 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.846915 | 1 | no | NA | 47550.4 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47550.4 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.1629e-07 | 2.06442e-06 | yes | NA | 65148 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337612 | 1 | no | 0.277014 | 65148 | Computed successfully. Mean diff=65148, median diff=-0.00230692. 95% bootstrap CI for mean diff: [-333.36, 195725]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 65148 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 65148 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534147 | 1 | no | NA | 65148 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65148 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19168e-07 | 2.06442e-06 | yes | NA | 50114.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338404 | 1 | no | 0.276542 | 50114.2 | Computed successfully. Mean diff=50114.2, median diff=0.0492415. 95% bootstrap CI for mean diff: [-391.345, 150756]. |
| HetUp-QL | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 50114.2 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 50114.2 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.736526 | 1 | no | NA | 50114.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50114.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.12 | 0.0107041 | yes | Computed successfully. |
| repeated_measures_anova | 0.997447 | 0.418168 | no | Computed successfully. |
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
