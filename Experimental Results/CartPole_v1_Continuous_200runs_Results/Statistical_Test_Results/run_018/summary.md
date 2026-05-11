# Statistical Summary: run_018.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20023e-07 | 2.08009e-06 | yes | NA | 44726.2 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.33677 | 1 | no | 0.277517 | 44726.2 | Computed successfully. Mean diff=44726.2, median diff=0.374867. 95% bootstrap CI for mean diff: [-160.773, 134220]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44726.2 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44726.2 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.424458 | 1 | no | NA | 44726.2 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44726.2 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.32786e-07 | 2.08009e-06 | yes | NA | 29947.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338563 | 1 | no | 0.276447 | 29947.1 | Computed successfully. Mean diff=29947.1, median diff=0.275574. 95% bootstrap CI for mean diff: [-334.012, 90161]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 29947.1 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 29947.1 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.609839 | 1 | no | NA | 29947.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 29947.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.24776e-07 | 2.08009e-06 | yes | NA | 42367.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337358 | 1 | no | 0.277166 | 42367.7 | Computed successfully. Mean diff=42367.7, median diff=0.159926. 95% bootstrap CI for mean diff: [-270.383, 127283]. |
| NASH-QL | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 42367.7 | Computed successfully. |
| NASH-QL | sign_test | 0.266846 | 1 | no | 0.384615 | 42367.7 | Wins=9, losses=4, ties=0. |
| NASH-QL | permutation_test | 0.530447 | 1 | no | NA | 42367.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42367.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.31581e-07 | 2.08009e-06 | yes | NA | 29454.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33817 | 1 | no | 0.276682 | 29454.2 | Computed successfully. Mean diff=29454.2, median diff=0.120248. 95% bootstrap CI for mean diff: [-283.807, 88617.3]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 29454.2 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 29454.2 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.593641 | 1 | no | NA | 29454.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 29454.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.8 | 0.0122955 | yes | Computed successfully. |
| repeated_measures_anova | 0.999943 | 0.416868 | no | Computed successfully. |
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
