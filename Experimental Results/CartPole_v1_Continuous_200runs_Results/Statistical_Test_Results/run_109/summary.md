# Statistical Summary: run_109.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20212e-07 | 2.08085e-06 | yes | NA | 44226.1 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336768 | 1 | no | 0.277518 | 44226.1 | Computed successfully. Mean diff=44226.1, median diff=0.379257. 95% bootstrap CI for mean diff: [-160.956, 132720]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44226.1 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44226.1 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426257 | 1 | no | NA | 44226.1 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44226.1 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.32379e-07 | 2.08085e-06 | yes | NA | 25089.9 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338071 | 1 | no | 0.27674 | 25089.9 | Computed successfully. Mean diff=25089.9, median diff=0.0829268. 95% bootstrap CI for mean diff: [-238.53, 75476.1]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 25089.9 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 25089.9 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.593241 | 1 | no | NA | 25089.9 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 25089.9 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.24151e-07 | 2.08085e-06 | yes | NA | 41167.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337213 | 1 | no | 0.277252 | 41167.7 | Computed successfully. Mean diff=41167.7, median diff=0.0334024. 95% bootstrap CI for mean diff: [-237.999, 123646]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 41167.7 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 41167.7 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.532347 | 1 | no | NA | 41167.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41167.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.3208e-07 | 2.08085e-06 | yes | NA | 29334.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338146 | 1 | no | 0.276696 | 29334.9 | Computed successfully. Mean diff=29334.9, median diff=0.0531713. 95% bootstrap CI for mean diff: [-285.726, 88257.5]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 29334.9 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 29334.9 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.593841 | 1 | no | NA | 29334.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 29334.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.53846 | 0.0489629 | yes | Computed successfully. |
| repeated_measures_anova | 1.00049 | 0.416584 | no | Computed successfully. |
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
