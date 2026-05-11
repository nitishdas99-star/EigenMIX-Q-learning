# Statistical Summary: run_193.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20161e-07 | 2.08065e-06 | yes | NA | 44334.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.33677 | 1 | no | 0.277517 | 44334.8 | Computed successfully. Mean diff=44334.8, median diff=0.553459. 95% bootstrap CI for mean diff: [-161.032, 133046]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44334.8 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44334.8 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.421758 | 1 | no | NA | 44334.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44334.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.29546e-07 | 2.08065e-06 | yes | NA | 26631.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337879 | 1 | no | 0.276855 | 26631.5 | Computed successfully. Mean diff=26631.5, median diff=0.0287902. 95% bootstrap CI for mean diff: [-219.475, 80079.6]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 26631.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 26631.5 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.594541 | 1 | no | NA | 26631.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 26631.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21119e-07 | 2.08065e-06 | yes | NA | 41316.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336857 | 1 | no | 0.277465 | 41316.6 | Computed successfully. Mean diff=41316.6, median diff=0.0742512. 95% bootstrap CI for mean diff: [-169.43, 124008]. |
| NASH-QL | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 41316.6 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 41316.6 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.459354 | 1 | no | NA | 41316.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41316.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.29616e-07 | 2.08065e-06 | yes | NA | 27612.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337741 | 1 | no | 0.276937 | 27612.4 | Computed successfully. Mean diff=27612.4, median diff=0.0414965. 95% bootstrap CI for mean diff: [-217.093, 83012]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 27612.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 27612.4 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.594541 | 1 | no | NA | 27612.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 27612.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.792 | 0.00798937 | yes | Computed successfully. |
| repeated_measures_anova | 1.0012 | 0.416213 | no | Computed successfully. |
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
