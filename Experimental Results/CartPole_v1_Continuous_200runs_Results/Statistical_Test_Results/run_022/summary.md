# Statistical Summary: run_022.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.19997e-07 | 2.07999e-06 | yes | NA | 44798.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336772 | 1 | no | 0.277515 | 44798.8 | Computed successfully. Mean diff=44798.8, median diff=0.43151. 95% bootstrap CI for mean diff: [-161.304, 134438]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44798.8 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44798.8 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.422858 | 1 | no | NA | 44798.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44798.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.26567e-07 | 2.07999e-06 | yes | NA | 29592.4 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337757 | 1 | no | 0.276928 | 29592.4 | Computed successfully. Mean diff=29592.4, median diff=-0.0234716. 95% bootstrap CI for mean diff: [-216.577, 88955.6]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 29592.4 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 29592.4 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.592141 | 1 | no | NA | 29592.4 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 29592.4 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20682e-07 | 2.07999e-06 | yes | NA | 42380.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336872 | 1 | no | 0.277456 | 42380.6 | Computed successfully. Mean diff=42380.6, median diff=-0.0842977. 95% bootstrap CI for mean diff: [-170.255, 127202]. |
| NASH-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 42380.6 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 42380.6 | Wins=5, losses=8, ties=0. |
| NASH-QL | permutation_test | 0.463854 | 1 | no | NA | 42380.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42380.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.26201e-07 | 2.07999e-06 | yes | NA | 31338.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337596 | 1 | no | 0.277024 | 31338.7 | Computed successfully. Mean diff=31338.7, median diff=-0.0194365. 95% bootstrap CI for mean diff: [-211.837, 94182.4]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 31338.7 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 31338.7 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.586841 | 1 | no | NA | 31338.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31338.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.696 | 0.045872 | yes | Computed successfully. |
| repeated_measures_anova | 1.00086 | 0.416392 | no | Computed successfully. |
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
