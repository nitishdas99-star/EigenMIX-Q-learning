# Statistical Summary: run_129.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16002e-07 | 2.06401e-06 | yes | NA | 67838.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337498 | 1 | no | 0.277082 | 67838.6 | Computed successfully. Mean diff=67838.6, median diff=0.534857. 95% bootstrap CI for mean diff: [-320.184, 203770]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.763672 | no | 0.384615 | 67838.6 | Computed successfully. |
| EAC-TD3 | sign_test | 0.266846 | 1 | no | 0.384615 | 67838.6 | Wins=9, losses=4, ties=0. |
| EAC-TD3 | permutation_test | 0.526947 | 1 | no | NA | 67838.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67838.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17487e-07 | 2.06401e-06 | yes | NA | 54714.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338406 | 1 | no | 0.276541 | 54714.5 | Computed successfully. Mean diff=54714.5, median diff=-1.5652. 95% bootstrap CI for mean diff: [-403.468, 164582]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 54714.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 54714.5 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.822118 | 1 | no | NA | 54714.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54714.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16181e-07 | 2.06401e-06 | yes | NA | 65715.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337601 | 1 | no | 0.27702 | 65715.1 | Computed successfully. Mean diff=65715.1, median diff=0.184515. 95% bootstrap CI for mean diff: [-332.405, 197425]. |
| NASH-QL | wilcoxon_signed_rank | 0.190918 | 0.763672 | no | 0.428571 | 65715.1 | Computed successfully. |
| NASH-QL | sign_test | 0.266846 | 1 | no | 0.384615 | 65715.1 | Wins=9, losses=4, ties=0. |
| NASH-QL | permutation_test | 0.527447 | 1 | no | NA | 65715.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65715.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17481e-07 | 2.06401e-06 | yes | NA | 56410.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338248 | 1 | no | 0.276635 | 56410.1 | Computed successfully. Mean diff=56410.1, median diff=0.167059. 95% bootstrap CI for mean diff: [-391.479, 169643]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 56410.1 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 56410.1 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.730627 | 1 | no | NA | 56410.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56410.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.384 | 0.0147129 | yes | Computed successfully. |
| repeated_measures_anova | 0.997078 | 0.41836 | no | Computed successfully. |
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
