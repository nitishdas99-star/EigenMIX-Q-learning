# Statistical Summary: run_105.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16034e-07 | 2.06414e-06 | yes | NA | 67682.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337498 | 1 | no | 0.277082 | 67682.6 | Computed successfully. Mean diff=67682.6, median diff=0.461377. 95% bootstrap CI for mean diff: [-320.274, 203302]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67682.6 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67682.6 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.524848 | 1 | no | NA | 67682.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67682.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.1994e-07 | 2.06414e-06 | yes | NA | 47678.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338536 | 1 | no | 0.276464 | 47678.5 | Computed successfully. Mean diff=47678.5, median diff=-0.135766. 95% bootstrap CI for mean diff: [-396.055, 143462]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | -0.0989011 | 47678.5 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 47678.5 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.781622 | 1 | no | NA | 47678.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47678.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16308e-07 | 2.06414e-06 | yes | NA | 65080.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337611 | 1 | no | 0.277015 | 65080.3 | Computed successfully. Mean diff=65080.3, median diff=-0.0147644. 95% bootstrap CI for mean diff: [-332.594, 195522]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 65080.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 65080.3 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534347 | 1 | no | NA | 65080.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65080.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18188e-07 | 2.06414e-06 | yes | NA | 53814 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338282 | 1 | no | 0.276615 | 53814 | Computed successfully. Mean diff=53814, median diff=0.0343781. 95% bootstrap CI for mean diff: [-388.06, 161850]. |
| HetUp-QL | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 53814 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 53814 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.718328 | 1 | no | NA | 53814 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 53814 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.7336 | 0.029727 | yes | Computed successfully. |
| repeated_measures_anova | 0.997396 | 0.418194 | no | Computed successfully. |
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
