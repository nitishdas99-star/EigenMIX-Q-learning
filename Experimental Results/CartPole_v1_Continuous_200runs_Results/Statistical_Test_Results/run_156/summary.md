# Statistical Summary: run_156.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20114e-07 | 2.08045e-06 | yes | NA | 44507.1 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336764 | 1 | no | 0.27752 | 44507.1 | Computed successfully. Mean diff=44507.1, median diff=0.308489. 95% bootstrap CI for mean diff: [-160.459, 133562]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44507.1 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44507.1 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422358 | 1 | no | NA | 44507.1 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44507.1 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.27549e-07 | 2.08045e-06 | yes | NA | 28753 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337773 | 1 | no | 0.276918 | 28753 | Computed successfully. Mean diff=28753, median diff=0.175114. 95% bootstrap CI for mean diff: [-217.037, 86438.8]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 28753 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 28753 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.593241 | 1 | no | NA | 28753 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 28753 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20917e-07 | 2.08045e-06 | yes | NA | 42106.8 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336877 | 1 | no | 0.277453 | 42106.8 | Computed successfully. Mean diff=42106.8, median diff=0.0743707. 95% bootstrap CI for mean diff: [-170.809, 126383]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 42106.8 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 42106.8 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.460554 | 1 | no | NA | 42106.8 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42106.8 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27151e-07 | 2.08045e-06 | yes | NA | 30345 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337644 | 1 | no | 0.276995 | 30345 | Computed successfully. Mean diff=30345, median diff=0.0779864. 95% bootstrap CI for mean diff: [-214.119, 91205.3]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 30345 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 30345 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.586241 | 1 | no | NA | 30345 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 30345 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.752 | 0.0294972 | yes | Computed successfully. |
| repeated_measures_anova | 1.00094 | 0.41635 | no | Computed successfully. |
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
