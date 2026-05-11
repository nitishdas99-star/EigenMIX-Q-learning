# Statistical Summary: run_097.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20149e-07 | 2.0806e-06 | yes | NA | 44297.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.33678 | 1 | no | 0.277511 | 44297.7 | Computed successfully. Mean diff=44297.7, median diff=0.710567. 95% bootstrap CI for mean diff: [-161.651, 132936]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44297.7 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44297.7 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.428457 | 1 | no | NA | 44297.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44297.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.29902e-07 | 2.0806e-06 | yes | NA | 26045.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337966 | 1 | no | 0.276803 | 26045.5 | Computed successfully. Mean diff=26045.5, median diff=-0.0645724. 95% bootstrap CI for mean diff: [-223.338, 78328.4]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 26045.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 26045.5 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.60344 | 1 | no | NA | 26045.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 26045.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20559e-07 | 2.0806e-06 | yes | NA | 42605.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336901 | 1 | no | 0.277439 | 42605.1 | Computed successfully. Mean diff=42605.1, median diff=0.077308. 95% bootstrap CI for mean diff: [-171.689, 127880]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 42605.1 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 42605.1 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.469253 | 1 | no | NA | 42605.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42605.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25049e-07 | 2.0806e-06 | yes | NA | 32664.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337654 | 1 | no | 0.276989 | 32664.9 | Computed successfully. Mean diff=32664.9, median diff=0.00046277. 95% bootstrap CI for mean diff: [-215.569, 98171.2]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 32664.9 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 32664.9 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.59544 | 1 | no | NA | 32664.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32664.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.952 | 0.00744984 | yes | Computed successfully. |
| repeated_measures_anova | 1.0009 | 0.41637 | no | Computed successfully. |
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
