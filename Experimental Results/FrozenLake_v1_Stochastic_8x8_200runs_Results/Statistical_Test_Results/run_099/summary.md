# Statistical Summary: run_099.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 1.09456e-05 | 4.29203e-05 | yes | NA | 295.945 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.13587 | 0.53719 | no | 0.4434 | 295.945 | Computed successfully. Mean diff=295.945, median diff=0.354028. 95% bootstrap CI for mean diff: [14.1776, 700.14]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.000244141 | 0.000976562 | yes | 1 | 295.945 | Computed successfully. |
| EAC-TD3 | sign_test | 0.000244141 | 0.000976562 | yes | 1 | 295.945 | Wins=13, losses=0, ties=0. |
| EAC-TD3 | permutation_test | 0.00019998 | 0.00079992 | yes | NA | 295.945 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 295.945 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 1.07301e-05 | 4.29203e-05 | yes | NA | 295.534 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.136379 | 0.53719 | no | 0.442767 | 295.534 | Computed successfully. Mean diff=295.534, median diff=0.354028. 95% bootstrap CI for mean diff: [13.7846, 700.648]. |
| TPN | wilcoxon_signed_rank | 0.000732422 | 0.000976562 | yes | 0.956044 | 295.534 | Computed successfully. |
| TPN | sign_test | 0.00341797 | 0.00341797 | yes | 0.846154 | 295.534 | Wins=12, losses=1, ties=0. |
| TPN | permutation_test | 0.00079992 | 0.00079992 | yes | NA | 295.534 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 295.534 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 1.12637e-05 | 4.29203e-05 | yes | NA | 297.027 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.134298 | 0.53719 | no | 0.445367 | 297.027 | Computed successfully. Mean diff=297.027, median diff=0.354028. 95% bootstrap CI for mean diff: [15.2929, 700.991]. |
| NASH-QL | wilcoxon_signed_rank | 0.000244141 | 0.000976562 | yes | 1 | 297.027 | Computed successfully. |
| NASH-QL | sign_test | 0.000244141 | 0.000976562 | yes | 1 | 297.027 | Wins=13, losses=0, ties=0. |
| NASH-QL | permutation_test | 0.00019998 | 0.00079992 | yes | NA | 297.027 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 297.027 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 1.07535e-05 | 4.29203e-05 | yes | NA | 295.488 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.136465 | 0.53719 | no | 0.44266 | 295.488 | Computed successfully. Mean diff=295.488, median diff=0.354028. 95% bootstrap CI for mean diff: [13.7395, 700.087]. |
| HetUp-QL | wilcoxon_signed_rank | 0.000244141 | 0.000976562 | yes | 1 | 295.488 | Computed successfully. |
| HetUp-QL | sign_test | 0.000244141 | 0.000976562 | yes | 1 | 295.488 | Wins=13, losses=0, ties=0. |
| HetUp-QL | permutation_test | 0.00019998 | 0.00079992 | yes | NA | 295.488 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 295.488 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 31.4123 | 2.52219e-06 | yes | Computed successfully. |
| repeated_measures_anova | 2.55752 | 0.0505388 | no | Computed successfully. |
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
