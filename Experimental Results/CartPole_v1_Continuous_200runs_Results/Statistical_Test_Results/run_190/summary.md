# Statistical Summary: run_190.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16125e-07 | 2.05516e-06 | yes | NA | 67415.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337483 | 1 | no | 0.277091 | 67415.8 | Computed successfully. Mean diff=67415.8, median diff=0.376245. 95% bootstrap CI for mean diff: [-318.412, 202498]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 67415.8 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67415.8 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.519648 | 1 | no | NA | 67415.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67415.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17849e-07 | 2.05516e-06 | yes | NA | 51901.4 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338375 | 1 | no | 0.27656 | 51901.4 | Computed successfully. Mean diff=51901.4, median diff=0.0711747. 95% bootstrap CI for mean diff: [-383.724, 156116]. |
| TPN | wilcoxon_signed_rank | 0.946045 | 1 | no | -0.032967 | 51901.4 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 51901.4 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.789321 | 1 | no | NA | 51901.4 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 51901.4 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.13789e-07 | 2.05516e-06 | yes | NA | 64767.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337251 | 1 | no | 0.277229 | 64767.4 | Computed successfully. Mean diff=64767.4, median diff=0.162742. 95% bootstrap CI for mean diff: [-202.044, 194448]. |
| NASH-QL | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 64767.4 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 64767.4 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.531647 | 1 | no | NA | 64767.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64767.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.16304e-07 | 2.05516e-06 | yes | NA | 50495.5 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337949 | 1 | no | 0.276813 | 50495.5 | Computed successfully. Mean diff=50495.5, median diff=0.178223. 95% bootstrap CI for mean diff: [-271.966, 151772]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 50495.5 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 50495.5 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.69923 | 1 | no | NA | 50495.5 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50495.5 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.6308 | 0.0203189 | yes | Computed successfully. |
| repeated_measures_anova | 0.998061 | 0.417848 | no | Computed successfully. |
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
