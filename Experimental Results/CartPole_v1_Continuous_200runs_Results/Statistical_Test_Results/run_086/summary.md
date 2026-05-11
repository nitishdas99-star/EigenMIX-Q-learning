# Statistical Summary: run_086.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20188e-07 | 2.08075e-06 | yes | NA | 44266.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336767 | 1 | no | 0.277519 | 44266.6 | Computed successfully. Mean diff=44266.6, median diff=0.252107. 95% bootstrap CI for mean diff: [-160.651, 132841]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44266.6 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44266.6 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.422858 | 1 | no | NA | 44266.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44266.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.25722e-07 | 2.08075e-06 | yes | NA | 31278 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337834 | 1 | no | 0.276882 | 31278 | Computed successfully. Mean diff=31278, median diff=0.00824969. 95% bootstrap CI for mean diff: [-225.18, 94030.5]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 31278 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 31278 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.609039 | 1 | no | NA | 31278 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 31278 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.2088e-07 | 2.08075e-06 | yes | NA | 41798.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336871 | 1 | no | 0.277457 | 41798.4 | Computed successfully. Mean diff=41798.4, median diff=-0.133358. 95% bootstrap CI for mean diff: [-169.935, 125456]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 41798.4 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41798.4 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.463554 | 1 | no | NA | 41798.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41798.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.28652e-07 | 2.08075e-06 | yes | NA | 28525.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337697 | 1 | no | 0.276963 | 28525.4 | Computed successfully. Mean diff=28525.4, median diff=-0.132645. 95% bootstrap CI for mean diff: [-215.985, 85749.2]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 28525.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 28525.4 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.587541 | 1 | no | NA | 28525.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28525.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.824 | 0.0434991 | yes | Computed successfully. |
| repeated_measures_anova | 1.00084 | 0.416403 | no | Computed successfully. |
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
