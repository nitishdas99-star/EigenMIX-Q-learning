# Statistical Summary: run_171.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20089e-07 | 2.08036e-06 | yes | NA | 44477.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336772 | 1 | no | 0.277515 | 44477.6 | Computed successfully. Mean diff=44477.6, median diff=0.541528. 95% bootstrap CI for mean diff: [-161.252, 133475]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44477.6 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44477.6 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422358 | 1 | no | NA | 44477.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44477.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.26504e-07 | 2.08036e-06 | yes | NA | 29550.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338063 | 1 | no | 0.276746 | 29550.2 | Computed successfully. Mean diff=29550.2, median diff=0.179623. 95% bootstrap CI for mean diff: [-234.696, 88870.1]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 29550.2 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 29550.2 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.642536 | 1 | no | NA | 29550.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 29550.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21069e-07 | 2.08036e-06 | yes | NA | 41422.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336877 | 1 | no | 0.277453 | 41422.7 | Computed successfully. Mean diff=41422.7, median diff=0.0252046. 95% bootstrap CI for mean diff: [-171.046, 124330]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 41422.7 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41422.7 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.462854 | 1 | no | NA | 41422.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41422.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25375e-07 | 2.08036e-06 | yes | NA | 31921.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337676 | 1 | no | 0.276976 | 31921.7 | Computed successfully. Mean diff=31921.7, median diff=0.173488. 95% bootstrap CI for mean diff: [-216.806, 95940.8]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 31921.7 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 31921.7 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.60244 | 1 | no | NA | 31921.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31921.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.728 | 0.0452674 | yes | Computed successfully. |
| repeated_measures_anova | 1.00075 | 0.416447 | no | Computed successfully. |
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
