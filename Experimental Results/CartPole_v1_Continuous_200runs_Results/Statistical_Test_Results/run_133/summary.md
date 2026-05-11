# Statistical Summary: run_133.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20103e-07 | 2.08041e-06 | yes | NA | 44550.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336763 | 1 | no | 0.277521 | 44550.7 | Computed successfully. Mean diff=44550.7, median diff=0.711053. 95% bootstrap CI for mean diff: [-160.372, 133692]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44550.7 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44550.7 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.422858 | 1 | no | NA | 44550.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44550.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.31783e-07 | 2.08041e-06 | yes | NA | 24790.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338012 | 1 | no | 0.276776 | 24790.3 | Computed successfully. Mean diff=24790.3, median diff=0.0816429. 95% bootstrap CI for mean diff: [-225.483, 74564.6]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 24790.3 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 24790.3 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.610539 | 1 | no | NA | 24790.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 24790.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20995e-07 | 2.08041e-06 | yes | NA | 41824.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336879 | 1 | no | 0.277452 | 41824.3 | Computed successfully. Mean diff=41824.3, median diff=-0.0413542. 95% bootstrap CI for mean diff: [-171.063, 125535]. |
| NASH-QL | wilcoxon_signed_rank | 0.541748 | 1 | no | 0.208791 | 41824.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41824.3 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.461754 | 1 | no | NA | 41824.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41824.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.29012e-07 | 2.08041e-06 | yes | NA | 27478.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.3377 | 1 | no | 0.276962 | 27478.2 | Computed successfully. Mean diff=27478.2, median diff=0.134325. 95% bootstrap CI for mean diff: [-211.799, 82603.9]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 27478.2 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 27478.2 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.591541 | 1 | no | NA | 27478.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 27478.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.2 | 0.0244059 | yes | Computed successfully. |
| repeated_measures_anova | 1.00133 | 0.416149 | no | Computed successfully. |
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
