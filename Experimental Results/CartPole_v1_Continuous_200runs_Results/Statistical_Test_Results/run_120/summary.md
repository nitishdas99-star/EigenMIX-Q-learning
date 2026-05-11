# Statistical Summary: run_120.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20252e-07 | 2.08101e-06 | yes | NA | 44221.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336757 | 1 | no | 0.277524 | 44221.6 | Computed successfully. Mean diff=44221.6, median diff=0.162258. 95% bootstrap CI for mean diff: [-160.184, 132704]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 44221.6 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44221.6 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.427457 | 1 | no | NA | 44221.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44221.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.25409e-07 | 2.08101e-06 | yes | NA | 31605.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337808 | 1 | no | 0.276897 | 31605.6 | Computed successfully. Mean diff=31605.6, median diff=0.072831. 95% bootstrap CI for mean diff: [-224.087, 95010.8]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 31605.6 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 31605.6 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.59744 | 1 | no | NA | 31605.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 31605.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20962e-07 | 2.08101e-06 | yes | NA | 41939.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336857 | 1 | no | 0.277465 | 41939.7 | Computed successfully. Mean diff=41939.7, median diff=-0.0368242. 95% bootstrap CI for mean diff: [-169.116, 125877]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 41939.7 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41939.7 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.454055 | 1 | no | NA | 41939.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41939.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25034e-07 | 2.08101e-06 | yes | NA | 32786.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337639 | 1 | no | 0.276998 | 32786.1 | Computed successfully. Mean diff=32786.1, median diff=0.0453377. 95% bootstrap CI for mean diff: [-215.31, 98533]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 32786.1 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 32786.1 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.585841 | 1 | no | NA | 32786.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32786.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 6.016 | 0.197957 | no | Computed successfully. |
| repeated_measures_anova | 1.00065 | 0.416503 | no | Computed successfully. |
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
