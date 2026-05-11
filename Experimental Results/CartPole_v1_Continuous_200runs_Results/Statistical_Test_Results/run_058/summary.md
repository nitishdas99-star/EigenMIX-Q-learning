# Statistical Summary: run_058.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16001e-07 | 2.064e-06 | yes | NA | 67838.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.3375 | 1 | no | 0.277081 | 67838.3 | Computed successfully. Mean diff=67838.3, median diff=0.434313. 95% bootstrap CI for mean diff: [-320.624, 203769]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 67838.3 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67838.3 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.524348 | 1 | no | NA | 67838.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67838.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17815e-07 | 2.064e-06 | yes | NA | 54718.4 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33837 | 1 | no | 0.276562 | 54718.4 | Computed successfully. Mean diff=54718.4, median diff=0.146918. 95% bootstrap CI for mean diff: [-398.15, 164588]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 54718.4 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 54718.4 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.785421 | 1 | no | NA | 54718.4 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54718.4 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16259e-07 | 2.064e-06 | yes | NA | 65715.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.3376 | 1 | no | 0.277021 | 65715.3 | Computed successfully. Mean diff=65715.3, median diff=-0.0500307. 95% bootstrap CI for mean diff: [-330.948, 197425]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 65715.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 65715.3 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534347 | 1 | no | NA | 65715.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65715.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17451e-07 | 2.064e-06 | yes | NA | 56411.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338237 | 1 | no | 0.276642 | 56411.4 | Computed successfully. Mean diff=56411.4, median diff=0.0756015. 95% bootstrap CI for mean diff: [-391.063, 169645]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 56411.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 56411.4 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.727527 | 1 | no | NA | 56411.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56411.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 5.41538 | 0.247268 | no | Computed successfully. |
| repeated_measures_anova | 0.997099 | 0.418349 | no | Computed successfully. |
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
