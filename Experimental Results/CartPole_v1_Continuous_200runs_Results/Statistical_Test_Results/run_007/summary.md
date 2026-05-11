# Statistical Summary: run_007.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16023e-07 | 2.06409e-06 | yes | NA | 67777.1 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337497 | 1 | no | 0.277083 | 67777.1 | Computed successfully. Mean diff=67777.1, median diff=0.518652. 95% bootstrap CI for mean diff: [-320.758, 203585]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.216309 | 0.865234 | no | 0.406593 | 67777.1 | Computed successfully. |
| EAC-TD3 | sign_test | 0.266846 | 1 | no | 0.384615 | 67777.1 | Wins=9, losses=4, ties=0. |
| EAC-TD3 | permutation_test | 0.519748 | 1 | no | NA | 67777.1 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67777.1 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19244e-07 | 2.06409e-06 | yes | NA | 48719.9 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338512 | 1 | no | 0.276478 | 48719.9 | Computed successfully. Mean diff=48719.9, median diff=0.157068. 95% bootstrap CI for mean diff: [-397.594, 146587]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 48719.9 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 48719.9 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.775622 | 1 | no | NA | 48719.9 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 48719.9 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.1651e-07 | 2.06409e-06 | yes | NA | 64329 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337616 | 1 | no | 0.277012 | 64329 | Computed successfully. Mean diff=64329, median diff=0.0901401. 95% bootstrap CI for mean diff: [-331.618, 193267]. |
| NASH-QL | wilcoxon_signed_rank | 0.273438 | 0.865234 | no | 0.362637 | 64329 | Computed successfully. |
| NASH-QL | sign_test | 0.266846 | 1 | no | 0.384615 | 64329 | Wins=9, losses=4, ties=0. |
| NASH-QL | permutation_test | 0.528347 | 1 | no | NA | 64329 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64329 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19075e-07 | 2.06409e-06 | yes | NA | 51302.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338372 | 1 | no | 0.276561 | 51302.1 | Computed successfully. Mean diff=51302.1, median diff=0.229202. 95% bootstrap CI for mean diff: [-389.518, 154320]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 51302.1 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 51302.1 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.725827 | 1 | no | NA | 51302.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 51302.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.5385 | 0.00892357 | yes | Computed successfully. |
| repeated_measures_anova | 0.997387 | 0.418199 | no | Computed successfully. |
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
