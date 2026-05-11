# Statistical Summary: run_163.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16035e-07 | 2.06414e-06 | yes | NA | 67767.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337492 | 1 | no | 0.277086 | 67767.8 | Computed successfully. Mean diff=67767.8, median diff=0.327152. 95% bootstrap CI for mean diff: [-319.287, 203556]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67767.8 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67767.8 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.528247 | 1 | no | NA | 67767.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67767.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18778e-07 | 2.06414e-06 | yes | NA | 51336 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338494 | 1 | no | 0.276488 | 51336 | Computed successfully. Mean diff=51336, median diff=-0.0752981. 95% bootstrap CI for mean diff: [-401.122, 154448]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | -0.0549451 | 51336 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 51336 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.818018 | 1 | no | NA | 51336 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 51336 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16319e-07 | 2.06414e-06 | yes | NA | 65441.2 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337604 | 1 | no | 0.277019 | 65441.2 | Computed successfully. Mean diff=65441.2, median diff=0.0251774. 95% bootstrap CI for mean diff: [-332.154, 196604]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 65441.2 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 65441.2 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.531347 | 1 | no | NA | 65441.2 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65441.2 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18499e-07 | 2.06414e-06 | yes | NA | 52886.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338294 | 1 | no | 0.276608 | 52886.9 | Computed successfully. Mean diff=52886.9, median diff=0.107433. 95% bootstrap CI for mean diff: [-387.306, 159066]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 52886.9 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 52886.9 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.707029 | 1 | no | NA | 52886.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 52886.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.128 | 0.0164244 | yes | Computed successfully. |
| repeated_measures_anova | 0.997298 | 0.418246 | no | Computed successfully. |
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
