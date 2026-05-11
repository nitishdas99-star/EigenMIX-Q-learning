# Statistical Summary: run_184.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.15999e-07 | 2.064e-06 | yes | NA | 67828.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337499 | 1 | no | 0.277081 | 67828.7 | Computed successfully. Mean diff=67828.7, median diff=0.488928. 95% bootstrap CI for mean diff: [-320.569, 203740]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 67828.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67828.7 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.524348 | 1 | no | NA | 67828.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67828.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18007e-07 | 2.064e-06 | yes | NA | 52706.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338384 | 1 | no | 0.276554 | 52706.5 | Computed successfully. Mean diff=52706.5, median diff=0.253925. 95% bootstrap CI for mean diff: [-398.022, 158543]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 52706.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 52706.5 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.762524 | 1 | no | NA | 52706.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 52706.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16525e-07 | 2.064e-06 | yes | NA | 64342.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337609 | 1 | no | 0.277016 | 64342.5 | Computed successfully. Mean diff=64342.5, median diff=0.231049. 95% bootstrap CI for mean diff: [-331.143, 193306]. |
| NASH-QL | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 64342.5 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 64342.5 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.531447 | 1 | no | NA | 64342.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64342.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1765e-07 | 2.064e-06 | yes | NA | 56070.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338215 | 1 | no | 0.276655 | 56070.9 | Computed successfully. Mean diff=56070.9, median diff=0.323903. 95% bootstrap CI for mean diff: [-386.603, 168616]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 56070.9 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 56070.9 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.70353 | 1 | no | NA | 56070.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56070.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 6.95385 | 0.138347 | no | Computed successfully. |
| repeated_measures_anova | 0.997157 | 0.418319 | no | Computed successfully. |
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
