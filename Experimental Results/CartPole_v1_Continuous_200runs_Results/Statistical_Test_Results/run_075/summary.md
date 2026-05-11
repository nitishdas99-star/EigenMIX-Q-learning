# Statistical Summary: run_075.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16131e-07 | 2.06453e-06 | yes | NA | 67207.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337497 | 1 | no | 0.277082 | 67207.5 | Computed successfully. Mean diff=67207.5, median diff=0.242923. 95% bootstrap CI for mean diff: [-320.439, 201876]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67207.5 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67207.5 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.521648 | 1 | no | NA | 67207.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67207.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19964e-07 | 2.06453e-06 | yes | NA | 47685.8 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338529 | 1 | no | 0.276468 | 47685.8 | Computed successfully. Mean diff=47685.8, median diff=0.0454334. 95% bootstrap CI for mean diff: [-394.124, 143483]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 47685.8 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 47685.8 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.773423 | 1 | no | NA | 47685.8 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47685.8 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16272e-07 | 2.06453e-06 | yes | NA | 65413.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337594 | 1 | no | 0.277025 | 65413.3 | Computed successfully. Mean diff=65413.3, median diff=0.0147993. 95% bootstrap CI for mean diff: [-330.878, 196517]. |
| NASH-QL | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 65413.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 65413.3 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.532547 | 1 | no | NA | 65413.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65413.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19299e-07 | 2.06453e-06 | yes | NA | 50883.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338243 | 1 | no | 0.276638 | 50883.7 | Computed successfully. Mean diff=50883.7, median diff=0.00270329. 95% bootstrap CI for mean diff: [-377.528, 153036]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 50883.7 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 50883.7 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.651635 | 1 | no | NA | 50883.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50883.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 6.95385 | 0.138347 | no | Computed successfully. |
| repeated_measures_anova | 0.997534 | 0.418122 | no | Computed successfully. |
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
