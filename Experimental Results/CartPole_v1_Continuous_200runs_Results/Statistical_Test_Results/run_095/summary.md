# Statistical Summary: run_095.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16054e-07 | 2.06403e-06 | yes | NA | 67840.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337482 | 1 | no | 0.277092 | 67840.7 | Computed successfully. Mean diff=67840.7, median diff=0.59976. 95% bootstrap CI for mean diff: [-318.583, 203773]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 67840.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67840.7 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.520548 | 1 | no | NA | 67840.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67840.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17182e-07 | 2.06403e-06 | yes | NA | 54733.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338229 | 1 | no | 0.276646 | 54733.7 | Computed successfully. Mean diff=54733.7, median diff=-0.0540532. 95% bootstrap CI for mean diff: [-372.17, 164595]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 54733.7 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 54733.7 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.723428 | 1 | no | NA | 54733.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54733.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16007e-07 | 2.06403e-06 | yes | NA | 65721.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337554 | 1 | no | 0.277049 | 65721.3 | Computed successfully. Mean diff=65721.3, median diff=0.076514. 95% bootstrap CI for mean diff: [-316.469, 197427]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 65721.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 65721.3 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.532847 | 1 | no | NA | 65721.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65721.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.16986e-07 | 2.06403e-06 | yes | NA | 56428.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338083 | 1 | no | 0.276734 | 56428.7 | Computed successfully. Mean diff=56428.7, median diff=-0.187843. 95% bootstrap CI for mean diff: [-355.426, 169653]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 56428.7 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 56428.7 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.664634 | 1 | no | NA | 56428.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56428.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.2615 | 0.0237767 | yes | Computed successfully. |
| repeated_measures_anova | 0.997351 | 0.418218 | no | Computed successfully. |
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
