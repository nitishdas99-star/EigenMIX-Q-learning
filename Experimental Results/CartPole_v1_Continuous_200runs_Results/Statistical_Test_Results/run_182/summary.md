# Statistical Summary: run_182.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16065e-07 | 2.06426e-06 | yes | NA | 67652.1 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337491 | 1 | no | 0.277086 | 67652.1 | Computed successfully. Mean diff=67652.1, median diff=0.528208. 95% bootstrap CI for mean diff: [-319.34, 203209]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67652.1 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67652.1 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.525047 | 1 | no | NA | 67652.1 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67652.1 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19966e-07 | 2.06426e-06 | yes | NA | 47566.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338552 | 1 | no | 0.276454 | 47566.6 | Computed successfully. Mean diff=47566.6, median diff=-0.0816468. 95% bootstrap CI for mean diff: [-396.7, 143128]. |
| TPN | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 47566.6 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 47566.6 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.776922 | 1 | no | NA | 47566.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47566.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16405e-07 | 2.06426e-06 | yes | NA | 64999 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337599 | 1 | no | 0.277022 | 64999 | Computed successfully. Mean diff=64999, median diff=0.0778457. 95% bootstrap CI for mean diff: [-330.29, 195275]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 64999 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 64999 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.533747 | 1 | no | NA | 64999 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64999 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18137e-07 | 2.06426e-06 | yes | NA | 53919.8 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338264 | 1 | no | 0.276625 | 53919.8 | Computed successfully. Mean diff=53919.8, median diff=-0.0412571. 95% bootstrap CI for mean diff: [-387.591, 162164]. |
| HetUp-QL | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 53919.8 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 53919.8 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.70423 | 1 | no | NA | 53919.8 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 53919.8 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.9807 | 0.0267818 | yes | Computed successfully. |
| repeated_measures_anova | 0.997436 | 0.418173 | no | Computed successfully. |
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
