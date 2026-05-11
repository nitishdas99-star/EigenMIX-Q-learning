# Statistical Summary: run_176.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16017e-07 | 2.06407e-06 | yes | NA | 67839 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337494 | 1 | no | 0.277084 | 67839 | Computed successfully. Mean diff=67839, median diff=0.291793. 95% bootstrap CI for mean diff: [-320.326, 203770]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67839 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67839 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.520848 | 1 | no | NA | 67839 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67839 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18036e-07 | 2.06407e-06 | yes | NA | 54721.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338343 | 1 | no | 0.276578 | 54721.3 | Computed successfully. Mean diff=54721.3, median diff=-0.0446848. 95% bootstrap CI for mean diff: [-394.012, 164589]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | -0.0769231 | 54721.3 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 54721.3 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.765623 | 1 | no | NA | 54721.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54721.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16269e-07 | 2.06407e-06 | yes | NA | 65715.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337597 | 1 | no | 0.277023 | 65715.7 | Computed successfully. Mean diff=65715.7, median diff=0.00239233. 95% bootstrap CI for mean diff: [-329.954, 197425]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 65715.7 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 65715.7 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.534047 | 1 | no | NA | 65715.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65715.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17762e-07 | 2.06407e-06 | yes | NA | 56410.6 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338244 | 1 | no | 0.276637 | 56410.6 | Computed successfully. Mean diff=56410.6, median diff=0.161637. 95% bootstrap CI for mean diff: [-389.374, 169645]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 56410.6 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 56410.6 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.729927 | 1 | no | NA | 56410.6 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56410.6 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 8.30769 | 0.0809355 | no | Computed successfully. |
| repeated_measures_anova | 0.997121 | 0.418338 | no | Computed successfully. |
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
