# Statistical Summary: run_124.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.24288e-07 | 2.09715e-06 | yes | NA | 11184.1 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.332712 | 1 | no | 0.279952 | 11184.1 | Computed successfully. Mean diff=11184.1, median diff=46.5678. 95% bootstrap CI for mean diff: [47.7355, 33374.7]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.000244141 | 0.000976562 | yes | 1 | 11184.1 | Computed successfully. |
| EAC-TD3 | sign_test | 0.000244141 | 0.000976562 | yes | 1 | 11184.1 | Wins=13, losses=0, ties=0. |
| EAC-TD3 | permutation_test | 0.00019998 | 0.00079992 | yes | NA | 11184.1 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 11184.1 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.37669e-07 | 2.09715e-06 | yes | NA | 7951.34 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.330121 | 1 | no | 0.281519 | 7951.34 | Computed successfully. Mean diff=7951.34, median diff=60.155. 95% bootstrap CI for mean diff: [48.152, 23659.3]. |
| TPN | wilcoxon_signed_rank | 0.000244141 | 0.000976562 | yes | 1 | 7951.34 | Computed successfully. |
| TPN | sign_test | 0.000244141 | 0.000976562 | yes | 1 | 7951.34 | Wins=13, losses=0, ties=0. |
| TPN | permutation_test | 0.00019998 | 0.00079992 | yes | NA | 7951.34 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 7951.34 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.43544e-07 | 2.09715e-06 | yes | NA | 6794.62 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.328856 | 1 | no | 0.282286 | 6794.62 | Computed successfully. Mean diff=6794.62, median diff=59.1897. 95% bootstrap CI for mean diff: [52.0383, 20186.7]. |
| NASH-QL | wilcoxon_signed_rank | 0.000244141 | 0.000976562 | yes | 1 | 6794.62 | Computed successfully. |
| NASH-QL | sign_test | 0.000244141 | 0.000976562 | yes | 1 | 6794.62 | Wins=13, losses=0, ties=0. |
| NASH-QL | permutation_test | 0.00019998 | 0.00079992 | yes | NA | 6794.62 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 6794.62 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.56635e-07 | 2.09715e-06 | yes | NA | 6736.28 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.327131 | 1 | no | 0.283337 | 6736.28 | Computed successfully. Mean diff=6736.28, median diff=58.3111. 95% bootstrap CI for mean diff: [49.881, 19973.5]. |
| HetUp-QL | wilcoxon_signed_rank | 0.000488281 | 0.000976562 | yes | 0.978022 | 6736.28 | Computed successfully. |
| HetUp-QL | sign_test | 0.00341797 | 0.00341797 | yes | 0.846154 | 6736.28 | Wins=12, losses=1, ties=0. |
| HetUp-QL | permutation_test | 0.00059994 | 0.00079992 | yes | NA | 6736.28 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 6736.28 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 25.7561 | 3.54375e-05 | yes | Computed successfully. |
| repeated_measures_anova | 1.02164 | 0.40571 | no | Computed successfully. |
| chi_square_contingency | NA | NA | no | Skipped: negative values detected. |
| two_proportion_z_test | NA | NA | no | Skipped: denominator information not provided in metric-style CSV. |

## Data Quality

- Missing technique cells: `0`
- Non-numeric technique cells: `0`
- Rows dropped per comparison:
  - `EAC-TD3`: `0`
  - `TPN`: `0`
  - `NASH-QL`: `0`
  - `HetUp-QL`: `0`
