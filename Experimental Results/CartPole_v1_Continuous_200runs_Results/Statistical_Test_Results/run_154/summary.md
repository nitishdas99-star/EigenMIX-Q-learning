# Statistical Summary: run_154.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.1605e-07 | 2.0642e-06 | yes | NA | 67841.2 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337478 | 1 | no | 0.277094 | 67841.2 | Computed successfully. Mean diff=67841.2, median diff=0.396483. 95% bootstrap CI for mean diff: [-318.134, 203773]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 67841.2 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67841.2 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.516648 | 1 | no | NA | 67841.2 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67841.2 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17733e-07 | 2.0642e-06 | yes | NA | 54726.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338294 | 1 | no | 0.276608 | 54726.7 | Computed successfully. Mean diff=54726.7, median diff=0.0990664. 95% bootstrap CI for mean diff: [-390.247, 164594]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 54726.7 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 54726.7 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.725527 | 1 | no | NA | 54726.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54726.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.1615e-07 | 2.0642e-06 | yes | NA | 65720 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337564 | 1 | no | 0.277043 | 65720 | Computed successfully. Mean diff=65720, median diff=-0.0767815. 95% bootstrap CI for mean diff: [-321.375, 197428]. |
| NASH-QL | wilcoxon_signed_rank | 0.541748 | 1 | no | 0.208791 | 65720 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 65720 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.533747 | 1 | no | NA | 65720 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65720 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17613e-07 | 2.0642e-06 | yes | NA | 56424.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338124 | 1 | no | 0.276709 | 56424.1 | Computed successfully. Mean diff=56424.1, median diff=0.258588. 95% bootstrap CI for mean diff: [-376.423, 169656]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 56424.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 56424.1 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.655334 | 1 | no | NA | 56424.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56424.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 8.55385 | 0.0732718 | no | Computed successfully. |
| repeated_measures_anova | 0.99729 | 0.418249 | no | Computed successfully. |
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
