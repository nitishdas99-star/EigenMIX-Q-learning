# Statistical Summary: run_103.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16092e-07 | 2.06437e-06 | yes | NA | 67753.1 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337473 | 1 | no | 0.277097 | 67753.1 | Computed successfully. Mean diff=67753.1, median diff=0.333262. 95% bootstrap CI for mean diff: [-316.845, 203509]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 67753.1 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67753.1 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.517148 | 1 | no | NA | 67753.1 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67753.1 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19414e-07 | 2.06437e-06 | yes | NA | 48537.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338489 | 1 | no | 0.276492 | 48537.1 | Computed successfully. Mean diff=48537.1, median diff=0.0026455. 95% bootstrap CI for mean diff: [-394.84, 146033]. |
| TPN | wilcoxon_signed_rank | 1 | 1 | no | -0.010989 | 48537.1 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 48537.1 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.760724 | 1 | no | NA | 48537.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 48537.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.1661e-07 | 2.06437e-06 | yes | NA | 64067.9 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33758 | 1 | no | 0.277034 | 64067.9 | Computed successfully. Mean diff=64067.9, median diff=0.0348894. 95% bootstrap CI for mean diff: [-326.47, 192475]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 64067.9 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 64067.9 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.533347 | 1 | no | NA | 64067.9 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64067.9 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17844e-07 | 2.06437e-06 | yes | NA | 55278.8 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338195 | 1 | no | 0.276667 | 55278.8 | Computed successfully. Mean diff=55278.8, median diff=0.151396. 95% bootstrap CI for mean diff: [-383.484, 166233]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 55278.8 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 55278.8 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.659334 | 1 | no | NA | 55278.8 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 55278.8 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.29231 | 0.0541943 | no | Computed successfully. |
| repeated_measures_anova | 0.997441 | 0.418171 | no | Computed successfully. |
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
