# Statistical Summary: run_141.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.1605e-07 | 2.0642e-06 | yes | NA | 67840.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337481 | 1 | no | 0.277092 | 67840.8 | Computed successfully. Mean diff=67840.8, median diff=0.303681. 95% bootstrap CI for mean diff: [-318.682, 203773]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67840.8 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67840.8 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.517148 | 1 | no | NA | 67840.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67840.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17382e-07 | 2.0642e-06 | yes | NA | 54726.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338295 | 1 | no | 0.276607 | 54726.6 | Computed successfully. Mean diff=54726.6, median diff=0.0480452. 95% bootstrap CI for mean diff: [-383.774, 164590]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 54726.6 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 54726.6 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.765323 | 1 | no | NA | 54726.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54726.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16055e-07 | 2.0642e-06 | yes | NA | 65721.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337556 | 1 | no | 0.277048 | 65721.1 | Computed successfully. Mean diff=65721.1, median diff=-0.0874872. 95% bootstrap CI for mean diff: [-318.105, 197427]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 65721.1 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 65721.1 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534447 | 1 | no | NA | 65721.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65721.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17918e-07 | 2.0642e-06 | yes | NA | 56414.8 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338207 | 1 | no | 0.27666 | 56414.8 | Computed successfully. Mean diff=56414.8, median diff=0.108794. 95% bootstrap CI for mean diff: [-383.63, 169648]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 56414.8 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 56414.8 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.710029 | 1 | no | NA | 56414.8 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56414.8 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 5.47692 | 0.241765 | no | Computed successfully. |
| repeated_measures_anova | 0.997249 | 0.418271 | no | Computed successfully. |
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
