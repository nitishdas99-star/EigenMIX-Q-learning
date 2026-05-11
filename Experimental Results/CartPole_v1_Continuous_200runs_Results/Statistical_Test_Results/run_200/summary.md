# Statistical Summary: run_200.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.1611e-07 | 2.06444e-06 | yes | NA | 67521.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337482 | 1 | no | 0.277092 | 67521.8 | Computed successfully. Mean diff=67521.8, median diff=0.614822. 95% bootstrap CI for mean diff: [-318.1, 202816]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67521.8 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67521.8 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.520148 | 1 | no | NA | 67521.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67521.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18143e-07 | 2.06444e-06 | yes | NA | 53370.4 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338295 | 1 | no | 0.276607 | 53370.4 | Computed successfully. Mean diff=53370.4, median diff=0.0876809. 95% bootstrap CI for mean diff: [-388.63, 160519]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 53370.4 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 53370.4 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.715028 | 1 | no | NA | 53370.4 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 53370.4 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16527e-07 | 2.06444e-06 | yes | NA | 64311.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337598 | 1 | no | 0.277022 | 64311.5 | Computed successfully. Mean diff=64311.5, median diff=0.164489. 95% bootstrap CI for mean diff: [-329.25, 193210]. |
| NASH-QL | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 64311.5 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 64311.5 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.531347 | 1 | no | NA | 64311.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64311.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18807e-07 | 2.06444e-06 | yes | NA | 53836.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338195 | 1 | no | 0.276667 | 53836.3 | Computed successfully. Mean diff=53836.3, median diff=0.267952. 95% bootstrap CI for mean diff: [-378.382, 161899]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 53836.3 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 53836.3 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.670733 | 1 | no | NA | 53836.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 53836.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 8 | 0.0915782 | no | Computed successfully. |
| repeated_measures_anova | 0.997285 | 0.418252 | no | Computed successfully. |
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
