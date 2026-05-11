# Statistical Summary: run_118.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 2.38096e-06 | 7.29468e-06 | yes | NA | -163.603 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.454987 | 1 | no | -0.214145 | -163.603 | Computed successfully. Mean diff=-163.603, median diff=0.4. 95% bootstrap CI for mean diff: [-608.007, 98.2702]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.0942383 | 0.376953 | no | 0.538462 | -163.603 | Computed successfully. |
| EAC-TD3 | sign_test | 0.266846 | 1 | no | 0.384615 | -163.603 | Wins=9, losses=4, ties=0. |
| EAC-TD3 | permutation_test | 0.994901 | 1 | no | NA | -163.603 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | -163.603 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 1.82367e-06 | 7.29468e-06 | yes | NA | -214.407 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.432467 | 1 | no | -0.225277 | -214.407 | Computed successfully. Mean diff=-214.407, median diff=0.4. 95% bootstrap CI for mean diff: [-764.847, 102.711]. |
| TPN | wilcoxon_signed_rank | 0.0942383 | 0.376953 | no | 0.538462 | -214.407 | Computed successfully. |
| TPN | sign_test | 0.266846 | 1 | no | 0.384615 | -214.407 | Wins=9, losses=4, ties=0. |
| TPN | permutation_test | 0.9951 | 1 | no | NA | -214.407 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | -214.407 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 2.28758e-06 | 7.29468e-06 | yes | NA | -180.373 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.450248 | 1 | no | -0.216457 | -180.373 | Computed successfully. Mean diff=-180.373, median diff=0.4. 95% bootstrap CI for mean diff: [-665.703, 108.117]. |
| NASH-QL | wilcoxon_signed_rank | 0.0942383 | 0.376953 | no | 0.538462 | -180.373 | Computed successfully. |
| NASH-QL | sign_test | 0.266846 | 1 | no | 0.384615 | -180.373 | Wins=9, losses=4, ties=0. |
| NASH-QL | permutation_test | 0.9953 | 1 | no | NA | -180.373 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | -180.373 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 3.09155e-06 | 7.29468e-06 | yes | NA | -137.159 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.476501 | 1 | no | -0.203832 | -137.159 | Computed successfully. Mean diff=-137.159, median diff=0.4. 95% bootstrap CI for mean diff: [-531.451, 103.513]. |
| HetUp-QL | wilcoxon_signed_rank | 0.0942383 | 0.376953 | no | 0.538462 | -137.159 | Computed successfully. |
| HetUp-QL | sign_test | 0.266846 | 1 | no | 0.384615 | -137.159 | Wins=9, losses=4, ties=0. |
| HetUp-QL | permutation_test | 0.994501 | 1 | no | NA | -137.159 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | -137.159 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 4.19512 | 0.380243 | no | Computed successfully. |
| repeated_measures_anova | 0.63291 | 0.641453 | no | Computed successfully. |
| chi_square_contingency | NA | NA | no | Skipped: negative values detected. |
| two_proportion_z_test | NA | NA | no | Skipped: denominator information not provided in metric-style CSV. |

## Data Quality

- Missing technique cells: `0`
- Non-numeric technique cells: `0`
- Rows dropped per comparison:
  - `EAC-TD3`: `0`
  - `TPN`: `0`
  - `NASH-QL`: `0`
  - `HetUp-QL`: `0`
