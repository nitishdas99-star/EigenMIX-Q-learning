# Statistical Summary: run_033.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.2013e-07 | 2.08052e-06 | yes | NA | 44654.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336746 | 1 | no | 0.277531 | 44654.7 | Computed successfully. Mean diff=44654.7, median diff=0.62024. 95% bootstrap CI for mean diff: [-158.66, 134001]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44654.7 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44654.7 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.426857 | 1 | no | NA | 44654.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44654.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.27328e-07 | 2.08052e-06 | yes | NA | 29147.9 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337905 | 1 | no | 0.276839 | 29147.9 | Computed successfully. Mean diff=29147.9, median diff=0.220554. 95% bootstrap CI for mean diff: [-225.7, 87641.8]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 29147.9 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 29147.9 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.616538 | 1 | no | NA | 29147.9 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 29147.9 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20896e-07 | 2.08052e-06 | yes | NA | 42148.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336839 | 1 | no | 0.277476 | 42148.3 | Computed successfully. Mean diff=42148.3, median diff=-0.0178334. 95% bootstrap CI for mean diff: [-167.508, 126500]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 42148.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 42148.3 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.447455 | 1 | no | NA | 42148.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42148.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27696e-07 | 2.08052e-06 | yes | NA | 29107.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337583 | 1 | no | 0.277031 | 29107.3 | Computed successfully. Mean diff=29107.3, median diff=0.0744837. 95% bootstrap CI for mean diff: [-208.545, 87479.5]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 29107.3 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 29107.3 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.577542 | 1 | no | NA | 29107.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 29107.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.088 | 0.0589371 | no | Computed successfully. |
| repeated_measures_anova | 1.0011 | 0.416266 | no | Computed successfully. |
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
