# Statistical Summary: run_076.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20223e-07 | 2.08089e-06 | yes | NA | 44274.9 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336758 | 1 | no | 0.277524 | 44274.9 | Computed successfully. Mean diff=44274.9, median diff=0.576987. 95% bootstrap CI for mean diff: [-159.834, 132864]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44274.9 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44274.9 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426257 | 1 | no | NA | 44274.9 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44274.9 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.27926e-07 | 2.08089e-06 | yes | NA | 28499.8 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337886 | 1 | no | 0.276851 | 28499.8 | Computed successfully. Mean diff=28499.8, median diff=0.274895. 95% bootstrap CI for mean diff: [-224.113, 85693]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 28499.8 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 28499.8 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.609839 | 1 | no | NA | 28499.8 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 28499.8 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20612e-07 | 2.08089e-06 | yes | NA | 42706.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336857 | 1 | no | 0.277465 | 42706.6 | Computed successfully. Mean diff=42706.6, median diff=0.212955. 95% bootstrap CI for mean diff: [-168.288, 128177]. |
| NASH-QL | wilcoxon_signed_rank | 0.30542 | 0.975586 | no | 0.340659 | 42706.6 | Computed successfully. |
| NASH-QL | sign_test | 0.266846 | 1 | no | 0.384615 | 42706.6 | Wins=9, losses=4, ties=0. |
| NASH-QL | permutation_test | 0.452055 | 1 | no | NA | 42706.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42706.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.29228e-07 | 2.08089e-06 | yes | NA | 27906.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337691 | 1 | no | 0.276967 | 27906.9 | Computed successfully. Mean diff=27906.9, median diff=0.205579. 95% bootstrap CI for mean diff: [-214.638, 83889]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 27906.9 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 27906.9 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.585841 | 1 | no | NA | 27906.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 27906.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.632 | 0.00856709 | yes | Computed successfully. |
| repeated_measures_anova | 1.00114 | 0.416248 | no | Computed successfully. |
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
