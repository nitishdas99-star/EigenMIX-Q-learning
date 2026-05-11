# Statistical Summary: run_124.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.1608e-07 | 2.06432e-06 | yes | NA | 67618.9 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337489 | 1 | no | 0.277088 | 67618.9 | Computed successfully. Mean diff=67618.9, median diff=0.615855. 95% bootstrap CI for mean diff: [-318.566, 203109]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 67618.9 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67618.9 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.529247 | 1 | no | NA | 67618.9 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67618.9 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18792e-07 | 2.06432e-06 | yes | NA | 50488.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338527 | 1 | no | 0.276469 | 50488.5 | Computed successfully. Mean diff=50488.5, median diff=-1.55694. 95% bootstrap CI for mean diff: [-402.007, 151908]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 50488.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 50488.5 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.842816 | 1 | no | NA | 50488.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 50488.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16326e-07 | 2.06432e-06 | yes | NA | 65186.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337594 | 1 | no | 0.277025 | 65186.7 | Computed successfully. Mean diff=65186.7, median diff=0.170003. 95% bootstrap CI for mean diff: [-330.165, 195837]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 65186.7 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 65186.7 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.532747 | 1 | no | NA | 65186.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65186.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18962e-07 | 2.06432e-06 | yes | NA | 51731 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338331 | 1 | no | 0.276585 | 51731 | Computed successfully. Mean diff=51731, median diff=0.134385. 95% bootstrap CI for mean diff: [-387.516, 155601]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 51731 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 51731 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.719028 | 1 | no | NA | 51731 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 51731 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 14.4 | 0.006122 | yes | Computed successfully. |
| repeated_measures_anova | 0.997368 | 0.418209 | no | Computed successfully. |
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
