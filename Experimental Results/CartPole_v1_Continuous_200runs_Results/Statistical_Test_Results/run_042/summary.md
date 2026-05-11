# Statistical Summary: run_042.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20122e-07 | 2.08049e-06 | yes | NA | 44631.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336747 | 1 | no | 0.27753 | 44631.5 | Computed successfully. Mean diff=44631.5, median diff=0.392725. 95% bootstrap CI for mean diff: [-158.672, 133932]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44631.5 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44631.5 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.422858 | 1 | no | NA | 44631.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44631.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28301e-07 | 2.08049e-06 | yes | NA | 27139.8 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337961 | 1 | no | 0.276806 | 27139.8 | Computed successfully. Mean diff=27139.8, median diff=0.100136. 95% bootstrap CI for mean diff: [-221.686, 81614.7]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 27139.8 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 27139.8 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.60154 | 1 | no | NA | 27139.8 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27139.8 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20571e-07 | 2.08049e-06 | yes | NA | 42653.2 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336862 | 1 | no | 0.277462 | 42653.2 | Computed successfully. Mean diff=42653.2, median diff=0.0599305. 95% bootstrap CI for mean diff: [-168.298, 128019]. |
| NASH-QL | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 42653.2 | Computed successfully. |
| NASH-QL | sign_test | 0.266846 | 1 | no | 0.384615 | 42653.2 | Wins=9, losses=4, ties=0. |
| NASH-QL | permutation_test | 0.458554 | 1 | no | NA | 42653.2 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42653.2 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.24861e-07 | 2.08049e-06 | yes | NA | 32916.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337599 | 1 | no | 0.277022 | 32916.9 | Computed successfully. Mean diff=32916.9, median diff=-0.0393587. 95% bootstrap CI for mean diff: [-212.445, 98919.9]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 32916.9 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 32916.9 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.578742 | 1 | no | NA | 32916.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32916.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.152 | 0.0574105 | no | Computed successfully. |
| repeated_measures_anova | 1.00101 | 0.416313 | no | Computed successfully. |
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
