# Statistical Summary: run_145.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.54866e-07 | 2.21947e-06 | yes | NA | 202.423 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.328187 | 1 | no | 0.282693 | 202.423 | Computed successfully. Mean diff=202.423, median diff=0.4. 95% bootstrap CI for mean diff: [0.450909, 601.636]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.000244141 | 0.000976562 | yes | 1 | 202.423 | Computed successfully. |
| EAC-TD3 | sign_test | 0.000244141 | 0.000976562 | yes | 1 | 202.423 | Wins=13, losses=0, ties=0. |
| EAC-TD3 | permutation_test | 0.00019998 | 0.00079992 | yes | NA | 202.423 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 202.423 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.89812e-07 | 2.21947e-06 | yes | NA | 153.128 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.339456 | 1 | no | 0.275917 | 153.128 | Computed successfully. Mean diff=153.128, median diff=0.16. 95% bootstrap CI for mean diff: [-4.61906, 462.762]. |
| TPN | wilcoxon_signed_rank | 0.0170898 | 0.0341797 | yes | 0.736264 | 153.128 | Computed successfully. |
| TPN | sign_test | 0.00341797 | 0.0102539 | yes | 0.846154 | 153.128 | Wins=12, losses=1, ties=0. |
| TPN | permutation_test | 0.494351 | 0.988701 | no | NA | 153.128 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 153.128 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.65058e-07 | 2.21947e-06 | yes | NA | 183.869 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.344317 | 1 | no | 0.273044 | 183.869 | Computed successfully. Mean diff=183.869, median diff=0.0444228. 95% bootstrap CI for mean diff: [-6.303, 558.958]. |
| NASH-QL | wilcoxon_signed_rank | 0.237061 | 0.237061 | no | 0.384615 | 183.869 | Computed successfully. |
| NASH-QL | sign_test | 0.266846 | 0.266846 | no | 0.384615 | 183.869 | Wins=9, losses=4, ties=0. |
| NASH-QL | permutation_test | 0.750325 | 0.988701 | no | NA | 183.869 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 183.869 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 6.51568e-07 | 2.21947e-06 | yes | NA | 160.806 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.31497 | 1 | no | 0.290863 | 160.806 | Computed successfully. Mean diff=160.806, median diff=0.4. 95% bootstrap CI for mean diff: [0.479519, 470.885]. |
| HetUp-QL | wilcoxon_signed_rank | 0.0012207 | 0.00366211 | yes | 0.934066 | 160.806 | Computed successfully. |
| HetUp-QL | sign_test | 0.0224609 | 0.0449219 | yes | 0.692308 | 160.806 | Wins=11, losses=2, ties=0. |
| HetUp-QL | permutation_test | 0.00119988 | 0.00359964 | yes | NA | 160.806 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 160.806 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 17.0202 | 0.00191552 | yes | Computed successfully. |
| repeated_measures_anova | 1.01632 | 0.408422 | no | Computed successfully. |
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
