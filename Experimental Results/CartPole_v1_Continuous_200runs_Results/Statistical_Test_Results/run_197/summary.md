# Statistical Summary: run_197.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20195e-07 | 2.08078e-06 | yes | NA | 44260.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336768 | 1 | no | 0.277518 | 44260.7 | Computed successfully. Mean diff=44260.7, median diff=0.574365. 95% bootstrap CI for mean diff: [-160.963, 132823]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.216309 | 0.865234 | no | 0.406593 | 44260.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44260.7 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.423058 | 1 | no | NA | 44260.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44260.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.31924e-07 | 2.08078e-06 | yes | NA | 30697.4 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338497 | 1 | no | 0.276487 | 30697.4 | Computed successfully. Mean diff=30697.4, median diff=0.104772. 95% bootstrap CI for mean diff: [-331.339, 92406.8]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 30697.4 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 30697.4 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.60384 | 1 | no | NA | 30697.4 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30697.4 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21674e-07 | 2.08078e-06 | yes | NA | 41652.2 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33695 | 1 | no | 0.277409 | 41652.2 | Computed successfully. Mean diff=41652.2, median diff=0.139278. 95% bootstrap CI for mean diff: [-185.91, 125037]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 41652.2 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 41652.2 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.468553 | 1 | no | NA | 41652.2 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41652.2 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.32579e-07 | 2.08078e-06 | yes | NA | 27691.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338089 | 1 | no | 0.27673 | 27691.9 | Computed successfully. Mean diff=27691.9, median diff=0.0851909. 95% bootstrap CI for mean diff: [-271.489, 83308.5]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 27691.9 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 27691.9 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.577542 | 1 | no | NA | 27691.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 27691.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.7231 | 0.0082334 | yes | Computed successfully. |
| repeated_measures_anova | 1.00067 | 0.416489 | no | Computed successfully. |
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
