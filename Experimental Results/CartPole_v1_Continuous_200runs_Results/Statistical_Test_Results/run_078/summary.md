# Statistical Summary: run_078.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.1605e-07 | 2.0642e-06 | yes | NA | 67803 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337485 | 1 | no | 0.27709 | 67803 | Computed successfully. Mean diff=67803, median diff=0.31097. 95% bootstrap CI for mean diff: [-318.374, 203661]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67803 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67803 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.527047 | 1 | no | NA | 67803 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67803 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18287e-07 | 2.0642e-06 | yes | NA | 53136 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338401 | 1 | no | 0.276544 | 53136 | Computed successfully. Mean diff=53136, median diff=-0.0304346. 95% bootstrap CI for mean diff: [-396.005, 159838]. |
| TPN | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 53136 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 53136 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.787721 | 1 | no | NA | 53136 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 53136 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16539e-07 | 2.0642e-06 | yes | NA | 64258.9 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337598 | 1 | no | 0.277023 | 64258.9 | Computed successfully. Mean diff=64258.9, median diff=0.103561. 95% bootstrap CI for mean diff: [-329.222, 193053]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 64258.9 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 64258.9 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.532747 | 1 | no | NA | 64258.9 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64258.9 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18909e-07 | 2.0642e-06 | yes | NA | 51823.8 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338311 | 1 | no | 0.276598 | 51823.8 | Computed successfully. Mean diff=51823.8, median diff=0.13239. 95% bootstrap CI for mean diff: [-385.824, 155875]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 51823.8 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 51823.8 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.69893 | 1 | no | NA | 51823.8 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 51823.8 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.7692 | 0.0292837 | yes | Computed successfully. |
| repeated_measures_anova | 0.997275 | 0.418257 | no | Computed successfully. |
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
