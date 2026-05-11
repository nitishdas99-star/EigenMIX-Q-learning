# Statistical Summary: run_150.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20182e-07 | 2.08073e-06 | yes | NA | 44235.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336774 | 1 | no | 0.277514 | 44235.6 | Computed successfully. Mean diff=44235.6, median diff=0.57561. 95% bootstrap CI for mean diff: [-161.375, 132749]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44235.6 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44235.6 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.423358 | 1 | no | NA | 44235.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44235.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.2606e-07 | 2.08073e-06 | yes | NA | 30081.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337868 | 1 | no | 0.276862 | 30081.2 | Computed successfully. Mean diff=30081.2, median diff=0.126936. 95% bootstrap CI for mean diff: [-223.778, 90438.9]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 30081.2 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 30081.2 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.59974 | 1 | no | NA | 30081.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30081.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20765e-07 | 2.08073e-06 | yes | NA | 42209.8 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336886 | 1 | no | 0.277447 | 42209.8 | Computed successfully. Mean diff=42209.8, median diff=0.128548. 95% bootstrap CI for mean diff: [-171.351, 126692]. |
| NASH-QL | wilcoxon_signed_rank | 0.30542 | 0.975586 | no | 0.340659 | 42209.8 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 42209.8 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.458554 | 1 | no | NA | 42209.8 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42209.8 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.2926e-07 | 2.08073e-06 | yes | NA | 27218 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337781 | 1 | no | 0.276913 | 27218 | Computed successfully. Mean diff=27218, median diff=0.140527. 95% bootstrap CI for mean diff: [-216.906, 81830.6]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 27218 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 27218 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.586141 | 1 | no | NA | 27218 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 27218 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.152 | 0.0574105 | no | Computed successfully. |
| repeated_measures_anova | 1.00095 | 0.416343 | no | Computed successfully. |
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
