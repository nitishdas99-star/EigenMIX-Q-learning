# Statistical Summary: run_111.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16118e-07 | 2.05409e-06 | yes | NA | 67439.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337489 | 1 | no | 0.277087 | 67439.5 | Computed successfully. Mean diff=67439.5, median diff=0.411031. 95% bootstrap CI for mean diff: [-319.474, 202570]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67439.5 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67439.5 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.521148 | 1 | no | NA | 67439.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67439.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18076e-07 | 2.05409e-06 | yes | NA | 48868.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338327 | 1 | no | 0.276588 | 48868.6 | Computed successfully. Mean diff=48868.6, median diff=0.0812015. 95% bootstrap CI for mean diff: [-349.345, 146982]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 48868.6 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 48868.6 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.759424 | 1 | no | NA | 48868.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 48868.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.13524e-07 | 2.05409e-06 | yes | NA | 64348.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337239 | 1 | no | 0.277237 | 64348.7 | Computed successfully. Mean diff=64348.7, median diff=-0.0185157. 95% bootstrap CI for mean diff: [-194.053, 193185]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 64348.7 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 64348.7 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534347 | 1 | no | NA | 64348.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64348.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.16357e-07 | 2.05409e-06 | yes | NA | 55670.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337936 | 1 | no | 0.276821 | 55670.7 | Computed successfully. Mean diff=55670.7, median diff=0.0230402. 95% bootstrap CI for mean diff: [-307.596, 167328]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 55670.7 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 55670.7 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.656034 | 1 | no | NA | 55670.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 55670.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 8.43077 | 0.0770137 | no | Computed successfully. |
| repeated_measures_anova | 0.998103 | 0.417826 | no | Computed successfully. |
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
