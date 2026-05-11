# Statistical Summary: run_037.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.13688e-07 | 2.04696e-06 | yes | NA | 44497 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336166 | 1 | no | 0.277878 | 44497 | Computed successfully. Mean diff=44497, median diff=14.7725. 95% bootstrap CI for mean diff: [-11.3252, 133377]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.0397949 | 0.15918 | no | 0.648352 | 44497 | Computed successfully. |
| EAC-TD3 | sign_test | 0.0224609 | 0.0898438 | no | 0.692308 | 44497 | Wins=11, losses=2, ties=0. |
| EAC-TD3 | permutation_test | 0.130187 | 0.520748 | no | NA | 44497 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44497 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.13623e-07 | 2.04696e-06 | yes | NA | 44479.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.336178 | 1 | no | 0.277871 | 44479.3 | Computed successfully. Mean diff=44479.3, median diff=12.3101. 95% bootstrap CI for mean diff: [-11.2858, 133327]. |
| TPN | wilcoxon_signed_rank | 0.0397949 | 0.15918 | no | 0.648352 | 44479.3 | Computed successfully. |
| TPN | sign_test | 0.0224609 | 0.0898438 | no | 0.692308 | 44479.3 | Wins=11, losses=2, ties=0. |
| TPN | permutation_test | 0.130187 | 0.520748 | no | NA | 44479.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 44479.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.12393e-07 | 2.04696e-06 | yes | NA | 56378.8 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336353 | 1 | no | 0.277766 | 56378.8 | Computed successfully. Mean diff=56378.8, median diff=11.621. 95% bootstrap CI for mean diff: [-21.853, 169029]. |
| NASH-QL | wilcoxon_signed_rank | 0.0478516 | 0.15918 | no | 0.626374 | 56378.8 | Computed successfully. |
| NASH-QL | sign_test | 0.0922852 | 0.18457 | no | 0.538462 | 56378.8 | Wins=10, losses=3, ties=0. |
| NASH-QL | permutation_test | 0.141586 | 0.520748 | no | NA | 56378.8 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56378.8 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1174e-07 | 2.04696e-06 | yes | NA | 66722.8 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.336483 | 1 | no | 0.277688 | 66722.8 | Computed successfully. Mean diff=66722.8, median diff=12.0322. 95% bootstrap CI for mean diff: [-36.0087, 200073]. |
| HetUp-QL | wilcoxon_signed_rank | 0.0803223 | 0.15918 | no | 0.56044 | 66722.8 | Computed successfully. |
| HetUp-QL | sign_test | 0.0922852 | 0.18457 | no | 0.538462 | 66722.8 | Wins=10, losses=3, ties=0. |
| HetUp-QL | permutation_test | 0.20018 | 0.520748 | no | NA | 66722.8 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 66722.8 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.1297 | 0.0251443 | yes | Computed successfully. |
| repeated_measures_anova | 1.00271 | 0.415433 | no | Computed successfully. |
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
