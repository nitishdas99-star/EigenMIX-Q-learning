# Statistical Summary: run_185.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20114e-07 | 2.08045e-06 | yes | NA | 44452.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336769 | 1 | no | 0.277518 | 44452.3 | Computed successfully. Mean diff=44452.3, median diff=0.186081. 95% bootstrap CI for mean diff: [-160.99, 133398]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44452.3 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44452.3 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.423758 | 1 | no | NA | 44452.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44452.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.26119e-07 | 2.08045e-06 | yes | NA | 29151.9 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338041 | 1 | no | 0.276758 | 29151.9 | Computed successfully. Mean diff=29151.9, median diff=0.187025. 95% bootstrap CI for mean diff: [-231.664, 87669.9]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 29151.9 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 29151.9 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.625637 | 1 | no | NA | 29151.9 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 29151.9 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20724e-07 | 2.08045e-06 | yes | NA | 42225.9 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336892 | 1 | no | 0.277444 | 42225.9 | Computed successfully. Mean diff=42225.9, median diff=-0.0315733. 95% bootstrap CI for mean diff: [-171.52, 126742]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 42225.9 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 42225.9 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.463454 | 1 | no | NA | 42225.9 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42225.9 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25319e-07 | 2.08045e-06 | yes | NA | 31847.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33769 | 1 | no | 0.276967 | 31847.4 | Computed successfully. Mean diff=31847.4, median diff=0.201135. 95% bootstrap CI for mean diff: [-217.288, 95720.8]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 31847.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 31847.4 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.586241 | 1 | no | NA | 31847.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31847.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 8.256 | 0.0826381 | no | Computed successfully. |
| repeated_measures_anova | 1.00079 | 0.416426 | no | Computed successfully. |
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
