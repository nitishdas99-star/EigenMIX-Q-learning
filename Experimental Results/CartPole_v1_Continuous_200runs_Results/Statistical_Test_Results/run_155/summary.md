# Statistical Summary: run_155.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16607e-07 | 2.06643e-06 | yes | NA | 64756 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.3375 | 1 | no | 0.277081 | 64756 | Computed successfully. Mean diff=64756, median diff=0.748272. 95% bootstrap CI for mean diff: [-317.376, 194519]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 64756 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 64756 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.527547 | 1 | no | NA | 64756 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 64756 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.20371e-07 | 2.06643e-06 | yes | NA | 45113.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33867 | 1 | no | 0.276384 | 45113.3 | Computed successfully. Mean diff=45113.3, median diff=-1.568. 95% bootstrap CI for mean diff: [-401.737, 135774]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 45113.3 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 45113.3 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.813819 | 1 | no | NA | 45113.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 45113.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.171e-07 | 2.06643e-06 | yes | NA | 61574.8 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337634 | 1 | no | 0.277001 | 61574.8 | Computed successfully. Mean diff=61574.8, median diff=0.138697. 95% bootstrap CI for mean diff: [-330.588, 185005]. |
| NASH-QL | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 61574.8 | Computed successfully. |
| NASH-QL | sign_test | 0.266846 | 1 | no | 0.384615 | 61574.8 | Wins=9, losses=4, ties=0. |
| NASH-QL | permutation_test | 0.530947 | 1 | no | NA | 61574.8 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 61574.8 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.20233e-07 | 2.06643e-06 | yes | NA | 47647.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338476 | 1 | no | 0.2765 | 47647.3 | Computed successfully. Mean diff=47647.3, median diff=0.293155. 95% bootstrap CI for mean diff: [-387.77, 143357]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 47647.3 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 47647.3 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.715128 | 1 | no | NA | 47647.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 47647.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.6 | 0.0477325 | yes | Computed successfully. |
| repeated_measures_anova | 0.997428 | 0.418177 | no | Computed successfully. |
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
