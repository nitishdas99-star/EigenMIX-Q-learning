# Statistical Summary: run_191.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 6.2212e-07 | 2.46633e-06 | yes | NA | 1214.24 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.345088 | 1 | no | 0.272591 | 1214.24 | Computed successfully. Mean diff=1214.24, median diff=0.600366. 95% bootstrap CI for mean diff: [-68.907, 3707.27]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.0942383 | 0.376953 | no | 0.538462 | 1214.24 | Computed successfully. |
| EAC-TD3 | sign_test | 0.0224609 | 0.0898438 | no | 0.692308 | 1214.24 | Wins=11, losses=2, ties=0. |
| EAC-TD3 | permutation_test | 0.547445 | 1 | no | NA | 1214.24 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 1214.24 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 6.16581e-07 | 2.46633e-06 | yes | NA | 1299.01 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.344833 | 1 | no | 0.27274 | 1299.01 | Computed successfully. Mean diff=1299.01, median diff=0.692035. 95% bootstrap CI for mean diff: [-70.8007, 3963.66]. |
| TPN | wilcoxon_signed_rank | 0.109863 | 0.376953 | no | 0.516484 | 1299.01 | Computed successfully. |
| TPN | sign_test | 0.0922852 | 0.276855 | no | 0.538462 | 1299.01 | Wins=10, losses=3, ties=0. |
| TPN | permutation_test | 0.548745 | 1 | no | NA | 1299.01 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 1299.01 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 6.4242e-07 | 2.46633e-06 | yes | NA | 1311.83 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.349272 | 1 | no | 0.270145 | 1311.83 | Computed successfully. Mean diff=1311.83, median diff=0.345029. 95% bootstrap CI for mean diff: [-97.9588, 4033.81]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 0.635498 | no | 0.164835 | 1311.83 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 0.581055 | no | 0.230769 | 1311.83 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.659034 | 1 | no | NA | 1311.83 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 1311.83 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 6.19396e-07 | 2.46633e-06 | yes | NA | 1214.48 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.345798 | 1 | no | 0.272174 | 1214.48 | Computed successfully. Mean diff=1214.48, median diff=0.46. 95% bootstrap CI for mean diff: [-71.1499, 3711.71]. |
| HetUp-QL | wilcoxon_signed_rank | 0.146484 | 0.376953 | no | 0.472527 | 1214.48 | Computed successfully. |
| HetUp-QL | sign_test | 0.0922852 | 0.276855 | no | 0.538462 | 1214.48 | Wins=10, losses=3, ties=0. |
| HetUp-QL | permutation_test | 0.567843 | 1 | no | NA | 1214.48 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 1214.48 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 7.95181 | 0.0933596 | no | Computed successfully. |
| repeated_measures_anova | 0.960179 | 0.437957 | no | Computed successfully. |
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
