# Statistical Summary: run_017.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.1605e-07 | 2.0642e-06 | yes | NA | 67840.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337482 | 1 | no | 0.277092 | 67840.7 | Computed successfully. Mean diff=67840.7, median diff=0.18968. 95% bootstrap CI for mean diff: [-317.651, 203774]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 67840.7 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67840.7 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.530747 | 1 | no | NA | 67840.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67840.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.1764e-07 | 2.0642e-06 | yes | NA | 54722.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338336 | 1 | no | 0.276583 | 54722.2 | Computed successfully. Mean diff=54722.2, median diff=-0.141872. 95% bootstrap CI for mean diff: [-396.21, 164590]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | -0.164835 | 54722.2 | Computed successfully. |
| TPN | sign_test | 0.266846 | 1 | no | -0.384615 | 54722.2 | Wins=4, losses=9, ties=0. |
| TPN | permutation_test | 0.773123 | 1 | no | NA | 54722.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54722.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16282e-07 | 2.0642e-06 | yes | NA | 65716.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337591 | 1 | no | 0.277027 | 65716.5 | Computed successfully. Mean diff=65716.5, median diff=-0.0936898. 95% bootstrap CI for mean diff: [-329.932, 197428]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 65716.5 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 65716.5 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534447 | 1 | no | NA | 65716.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65716.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17649e-07 | 2.0642e-06 | yes | NA | 56413.5 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338218 | 1 | no | 0.276653 | 56413.5 | Computed successfully. Mean diff=56413.5, median diff=-0.105395. 95% bootstrap CI for mean diff: [-386.671, 169648]. |
| HetUp-QL | wilcoxon_signed_rank | 0.946045 | 1 | no | -0.032967 | 56413.5 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 56413.5 | Wins=5, losses=8, ties=0. |
| HetUp-QL | permutation_test | 0.716728 | 1 | no | NA | 56413.5 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56413.5 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.376 | 0.0523585 | no | Computed successfully. |
| repeated_measures_anova | 0.99717 | 0.418312 | no | Computed successfully. |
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
