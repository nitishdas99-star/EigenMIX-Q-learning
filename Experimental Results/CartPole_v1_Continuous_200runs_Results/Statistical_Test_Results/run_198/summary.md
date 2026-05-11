# Statistical Summary: run_198.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.2022e-07 | 2.08088e-06 | yes | NA | 44230.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336765 | 1 | no | 0.27752 | 44230.7 | Computed successfully. Mean diff=44230.7, median diff=0.398144. 95% bootstrap CI for mean diff: [-160.916, 132732]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.216309 | 0.865234 | no | 0.406593 | 44230.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44230.7 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.421858 | 1 | no | NA | 44230.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44230.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.25867e-07 | 2.08088e-06 | yes | NA | 30650.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337832 | 1 | no | 0.276883 | 30650.5 | Computed successfully. Mean diff=30650.5, median diff=-0.0437628. 95% bootstrap CI for mean diff: [-222.701, 92144.8]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 30650.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 30650.5 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.60424 | 1 | no | NA | 30650.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30650.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21016e-07 | 2.08088e-06 | yes | NA | 41672.9 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336874 | 1 | no | 0.277454 | 41672.9 | Computed successfully. Mean diff=41672.9, median diff=-0.0325846. 95% bootstrap CI for mean diff: [-170.195, 125080]. |
| NASH-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 41672.9 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 41672.9 | Wins=5, losses=8, ties=0. |
| NASH-QL | permutation_test | 0.463854 | 1 | no | NA | 41672.9 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41672.9 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25285e-07 | 2.08088e-06 | yes | NA | 33339 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337675 | 1 | no | 0.276976 | 33339 | Computed successfully. Mean diff=33339, median diff=0.0842225. 95% bootstrap CI for mean diff: [-219.849, 100198]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 33339 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 33339 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.593241 | 1 | no | NA | 33339 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 33339 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 14.464 | 0.00595234 | yes | Computed successfully. |
| repeated_measures_anova | 1.00061 | 0.416522 | no | Computed successfully. |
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
