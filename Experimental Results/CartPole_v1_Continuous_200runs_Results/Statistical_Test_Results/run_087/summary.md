# Statistical Summary: run_087.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16078e-07 | 2.06431e-06 | yes | NA | 67692.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.33748 | 1 | no | 0.277093 | 67692.6 | Computed successfully. Mean diff=67692.6, median diff=0.335886. 95% bootstrap CI for mean diff: [-318.284, 203328]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67692.6 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67692.6 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.517048 | 1 | no | NA | 67692.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67692.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.1929e-07 | 2.06431e-06 | yes | NA | 50487.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338397 | 1 | no | 0.276546 | 50487.1 | Computed successfully. Mean diff=50487.1, median diff=0.075244. 95% bootstrap CI for mean diff: [-389.82, 151877]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 50487.1 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 50487.1 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.741726 | 1 | no | NA | 50487.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 50487.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16466e-07 | 2.06431e-06 | yes | NA | 64639.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337584 | 1 | no | 0.277031 | 64639.5 | Computed successfully. Mean diff=64639.5, median diff=-0.0634463. 95% bootstrap CI for mean diff: [-327.999, 194192]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 64639.5 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 64639.5 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534447 | 1 | no | NA | 64639.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64639.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19056e-07 | 2.06431e-06 | yes | NA | 51869 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338196 | 1 | no | 0.276666 | 51869 | Computed successfully. Mean diff=51869, median diff=0.0973353. 95% bootstrap CI for mean diff: [-374.113, 155986]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 51869 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 51869 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.655334 | 1 | no | NA | 51869 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 51869 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 7.63077 | 0.106079 | no | Computed successfully. |
| repeated_measures_anova | 0.997469 | 0.418156 | no | Computed successfully. |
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
