# Statistical Summary: run_056.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16094e-07 | 2.06048e-06 | yes | NA | 67686.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337482 | 1 | no | 0.277092 | 67686.6 | Computed successfully. Mean diff=67686.6, median diff=0.297593. 95% bootstrap CI for mean diff: [-318.587, 203310]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 67686.6 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67686.6 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.516348 | 1 | no | NA | 67686.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67686.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.15119e-07 | 2.06048e-06 | yes | NA | 49914.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337944 | 1 | no | 0.276816 | 49914.2 | Computed successfully. Mean diff=49914.2, median diff=-0.0651121. 95% bootstrap CI for mean diff: [-256.299, 150018]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 49914.2 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 49914.2 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.716228 | 1 | no | NA | 49914.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 49914.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.15229e-07 | 2.06048e-06 | yes | NA | 65130 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337439 | 1 | no | 0.277117 | 65130 | Computed successfully. Mean diff=65130, median diff=0.0182832. 95% bootstrap CI for mean diff: [-272.124, 195608]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 65130 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 65130 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.532547 | 1 | no | NA | 65130 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65130 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18346e-07 | 2.06048e-06 | yes | NA | 54471.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338168 | 1 | no | 0.276683 | 54471.3 | Computed successfully. Mean diff=54471.3, median diff=0.0719523. 95% bootstrap CI for mean diff: [-369.729, 163798]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 54471.3 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 54471.3 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.679032 | 1 | no | NA | 54471.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 54471.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.1231 | 0.0164591 | yes | Computed successfully. |
| repeated_measures_anova | 0.997753 | 0.418008 | no | Computed successfully. |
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
