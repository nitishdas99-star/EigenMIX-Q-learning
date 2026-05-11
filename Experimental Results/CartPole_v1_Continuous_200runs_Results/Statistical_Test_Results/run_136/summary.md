# Statistical Summary: run_136.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16018e-07 | 2.06407e-06 | yes | NA | 67838.9 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337495 | 1 | no | 0.277084 | 67838.9 | Computed successfully. Mean diff=67838.9, median diff=0.393248. 95% bootstrap CI for mean diff: [-319.785, 203771]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67838.9 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67838.9 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.528547 | 1 | no | NA | 67838.9 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67838.9 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17672e-07 | 2.06407e-06 | yes | NA | 54710.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338442 | 1 | no | 0.27652 | 54710.6 | Computed successfully. Mean diff=54710.6, median diff=-1.56773. 95% bootstrap CI for mean diff: [-405.672, 164579]. |
| TPN | wilcoxon_signed_rank | 0.541748 | 1 | no | -0.208791 | 54710.6 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 54710.6 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.845615 | 1 | no | NA | 54710.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54710.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16256e-07 | 2.06407e-06 | yes | NA | 65713.8 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337611 | 1 | no | 0.277015 | 65713.8 | Computed successfully. Mean diff=65713.8, median diff=0.00688037. 95% bootstrap CI for mean diff: [-333.071, 197424]. |
| NASH-QL | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 65713.8 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 65713.8 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.531947 | 1 | no | NA | 65713.8 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65713.8 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17389e-07 | 2.06407e-06 | yes | NA | 56413.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33822 | 1 | no | 0.276652 | 56413.3 | Computed successfully. Mean diff=56413.3, median diff=0.155244. 95% bootstrap CI for mean diff: [-390.667, 169646]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 56413.3 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 56413.3 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.717828 | 1 | no | NA | 56413.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56413.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.504 | 0.00905852 | yes | Computed successfully. |
| repeated_measures_anova | 0.997068 | 0.418365 | no | Computed successfully. |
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
