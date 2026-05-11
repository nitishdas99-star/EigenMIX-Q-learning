# Statistical Summary: run_014.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16064e-07 | 2.06426e-06 | yes | NA | 67463.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337503 | 1 | no | 0.277079 | 67463.5 | Computed successfully. Mean diff=67463.5, median diff=0.329811. 95% bootstrap CI for mean diff: [-320.413, 202645]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 67463.5 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67463.5 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.529347 | 1 | no | NA | 67463.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67463.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18914e-07 | 2.06426e-06 | yes | NA | 49550.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338559 | 1 | no | 0.27645 | 49550.5 | Computed successfully. Mean diff=49550.5, median diff=-1.5667. 95% bootstrap CI for mean diff: [-403.864, 149093]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 49550.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 49550.5 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.842816 | 1 | no | NA | 49550.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 49550.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16318e-07 | 2.06426e-06 | yes | NA | 64984.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337611 | 1 | no | 0.277015 | 64984.4 | Computed successfully. Mean diff=64984.4, median diff=0.098458. 95% bootstrap CI for mean diff: [-332.999, 195233]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 64984.4 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 64984.4 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.533847 | 1 | no | NA | 64984.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64984.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1832e-07 | 2.06426e-06 | yes | NA | 52992.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338321 | 1 | no | 0.276591 | 52992.3 | Computed successfully. Mean diff=52992.3, median diff=0.0470962. 95% bootstrap CI for mean diff: [-391.369, 159388]. |
| HetUp-QL | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 52992.3 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 52992.3 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.740126 | 1 | no | NA | 52992.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 52992.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.152 | 0.0574105 | no | Computed successfully. |
| repeated_measures_anova | 0.997297 | 0.418246 | no | Computed successfully. |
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
