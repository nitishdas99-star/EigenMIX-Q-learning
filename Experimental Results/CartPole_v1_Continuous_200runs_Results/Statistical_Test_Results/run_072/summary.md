# Statistical Summary: run_072.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16019e-07 | 2.06408e-06 | yes | NA | 67732 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337501 | 1 | no | 0.27708 | 67732 | Computed successfully. Mean diff=67732, median diff=0.434261. 95% bootstrap CI for mean diff: [-320.484, 203450]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67732 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67732 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.528247 | 1 | no | NA | 67732 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67732 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18154e-07 | 2.06408e-06 | yes | NA | 53527.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338431 | 1 | no | 0.276526 | 53527.2 | Computed successfully. Mean diff=53527.2, median diff=0.106769. 95% bootstrap CI for mean diff: [-400.239, 161021]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 53527.2 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 53527.2 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.80372 | 1 | no | NA | 53527.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 53527.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16463e-07 | 2.06408e-06 | yes | NA | 64484.9 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337622 | 1 | no | 0.277008 | 64484.9 | Computed successfully. Mean diff=64484.9, median diff=-0.0608383. 95% bootstrap CI for mean diff: [-333.458, 193738]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 64484.9 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 64484.9 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534347 | 1 | no | NA | 64484.9 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64484.9 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17887e-07 | 2.06408e-06 | yes | NA | 54037.6 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338264 | 1 | no | 0.276626 | 54037.6 | Computed successfully. Mean diff=54037.6, median diff=-0.0872437. 95% bootstrap CI for mean diff: [-390.019, 162517]. |
| HetUp-QL | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 54037.6 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 54037.6 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.69533 | 1 | no | NA | 54037.6 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 54037.6 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.0116 | 0.0264341 | yes | Computed successfully. |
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
