# Statistical Summary: run_090.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.19971e-07 | 2.07988e-06 | yes | NA | 44844.2 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336779 | 1 | no | 0.277511 | 44844.2 | Computed successfully. Mean diff=44844.2, median diff=0.359636. 95% bootstrap CI for mean diff: [-161.383, 134575]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 44844.2 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44844.2 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.430857 | 1 | no | NA | 44844.2 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44844.2 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28215e-07 | 2.07988e-06 | yes | NA | 28096.9 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337825 | 1 | no | 0.276887 | 28096.9 | Computed successfully. Mean diff=28096.9, median diff=0.0786744. 95% bootstrap CI for mean diff: [-220.308, 84474.8]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 28096.9 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 28096.9 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.593941 | 1 | no | NA | 28096.9 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 28096.9 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21146e-07 | 2.07988e-06 | yes | NA | 41506.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336885 | 1 | no | 0.277448 | 41506.6 | Computed successfully. Mean diff=41506.6, median diff=-0.0617917. 95% bootstrap CI for mean diff: [-171.566, 124584]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 41506.6 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41506.6 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.463554 | 1 | no | NA | 41506.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41506.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.24758e-07 | 2.07988e-06 | yes | NA | 33396.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33755 | 1 | no | 0.277051 | 33396.9 | Computed successfully. Mean diff=33396.9, median diff=0.0287282. 95% bootstrap CI for mean diff: [-211.48, 100354]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 33396.9 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 33396.9 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.577542 | 1 | no | NA | 33396.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 33396.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 7.424 | 0.115108 | no | Computed successfully. |
| repeated_measures_anova | 1.00079 | 0.416427 | no | Computed successfully. |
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
