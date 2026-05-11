# Statistical Summary: run_068.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16097e-07 | 2.05954e-06 | yes | NA | 67722.9 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337476 | 1 | no | 0.277095 | 67722.9 | Computed successfully. Mean diff=67722.9, median diff=0.539424. 95% bootstrap CI for mean diff: [-317.05, 203418]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.216309 | 0.865234 | no | 0.406593 | 67722.9 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67722.9 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.515748 | 1 | no | NA | 67722.9 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67722.9 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.14884e-07 | 2.05954e-06 | yes | NA | 50973.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337984 | 1 | no | 0.276793 | 50973.1 | Computed successfully. Mean diff=50973.1, median diff=0.0984336. 95% bootstrap CI for mean diff: [-260.776, 153207]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 50973.1 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 50973.1 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.772023 | 1 | no | NA | 50973.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 50973.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.15932e-07 | 2.05954e-06 | yes | NA | 64087.2 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33751 | 1 | no | 0.277075 | 64087.2 | Computed successfully. Mean diff=64087.2, median diff=-0.0405766. 95% bootstrap CI for mean diff: [-297.86, 192505]. |
| NASH-QL | wilcoxon_signed_rank | 0.541748 | 1 | no | 0.208791 | 64087.2 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 64087.2 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.532947 | 1 | no | NA | 64087.2 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64087.2 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.16102e-07 | 2.05954e-06 | yes | NA | 50819.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337972 | 1 | no | 0.276799 | 50819.7 | Computed successfully. Mean diff=50819.7, median diff=0.0603326. 95% bootstrap CI for mean diff: [-282.818, 152755]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 50819.7 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 50819.7 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.675632 | 1 | no | NA | 50819.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50819.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.78462 | 0.0442164 | yes | Computed successfully. |
| repeated_measures_anova | 0.997797 | 0.417985 | no | Computed successfully. |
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
