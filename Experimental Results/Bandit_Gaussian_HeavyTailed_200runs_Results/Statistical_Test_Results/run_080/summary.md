# Statistical Summary: run_080.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 8.72587e-07 | 3.21614e-06 | yes | NA | -324.645 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.375476 | 1 | no | -0.255284 | -324.645 | Computed successfully. Mean diff=-324.645, median diff=0.0381219. 95% bootstrap CI for mean diff: [-1044.09, 57.861]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | -324.645 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | -324.645 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.840216 | 1 | no | NA | -324.645 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | -324.645 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 8.04034e-07 | 3.21614e-06 | yes | NA | -402.09 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.369419 | 1 | no | -0.258652 | -402.09 | Computed successfully. Mean diff=-402.09, median diff=0.0407109. 95% bootstrap CI for mean diff: [-1279.38, 60.8102]. |
| TPN | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | -402.09 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | -402.09 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.832417 | 1 | no | NA | -402.09 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | -402.09 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 8.57157e-07 | 3.21614e-06 | yes | NA | -352.559 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.37304 | 1 | no | -0.256634 | -352.559 | Computed successfully. Mean diff=-352.559, median diff=0.0437916. 95% bootstrap CI for mean diff: [-1130.64, 64.4069]. |
| NASH-QL | wilcoxon_signed_rank | 1 | 1 | no | -0.010989 | -352.559 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | -352.559 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.79742 | 1 | no | NA | -352.559 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | -352.559 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 9.35944e-07 | 3.21614e-06 | yes | NA | -286.452 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.379398 | 1 | no | -0.253123 | -286.452 | Computed successfully. Mean diff=-286.452, median diff=0.0410994. 95% bootstrap CI for mean diff: [-929.267, 61.3352]. |
| HetUp-QL | wilcoxon_signed_rank | 0.892578 | 1 | no | -0.0549451 | -286.452 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | -286.452 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.806219 | 1 | no | NA | -286.452 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | -286.452 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 0.292683 | 0.990282 | no | Computed successfully. |
| repeated_measures_anova | 0.860325 | 0.49454 | no | Computed successfully. |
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
