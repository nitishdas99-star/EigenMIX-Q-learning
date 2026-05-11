# Statistical Summary: run_039.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.19546e-07 | 2.07819e-06 | yes | NA | 46265.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336761 | 1 | no | 0.277522 | 46265.6 | Computed successfully. Mean diff=46265.6, median diff=0.496244. 95% bootstrap CI for mean diff: [-159.183, 138835]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 46265.6 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 46265.6 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.421658 | 1 | no | NA | 46265.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 46265.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.33852e-07 | 2.07819e-06 | yes | NA | 29107.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338601 | 1 | no | 0.276425 | 29107.6 | Computed successfully. Mean diff=29107.6, median diff=0.0233983. 95% bootstrap CI for mean diff: [-334.936, 87642.4]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 29107.6 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 29107.6 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.610339 | 1 | no | NA | 29107.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 29107.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.2383e-07 | 2.07819e-06 | yes | NA | 43547.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337271 | 1 | no | 0.277218 | 43547.6 | Computed successfully. Mean diff=43547.6, median diff=0.03141. 95% bootstrap CI for mean diff: [-255.782, 130805]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 43547.6 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 43547.6 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.532147 | 1 | no | NA | 43547.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 43547.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.30988e-07 | 2.07819e-06 | yes | NA | 31428.8 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338112 | 1 | no | 0.276716 | 31428.8 | Computed successfully. Mean diff=31428.8, median diff=0.0124038. 95% bootstrap CI for mean diff: [-298.87, 94549.8]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 31428.8 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 31428.8 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.580042 | 1 | no | NA | 31428.8 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31428.8 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 14.2769 | 0.00646172 | yes | Computed successfully. |
| repeated_measures_anova | 1.00026 | 0.416705 | no | Computed successfully. |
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
