# Statistical Summary: run_148.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.1603e-07 | 2.05979e-06 | yes | NA | 67839.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337491 | 1 | no | 0.277086 | 67839.4 | Computed successfully. Mean diff=67839.4, median diff=0.33406. 95% bootstrap CI for mean diff: [-319.999, 203771]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 67839.4 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67839.4 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.516548 | 1 | no | NA | 67839.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67839.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.16109e-07 | 2.05979e-06 | yes | NA | 54743.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338139 | 1 | no | 0.2767 | 54743.5 | Computed successfully. Mean diff=54743.5, median diff=0.0811147. 95% bootstrap CI for mean diff: [-335.056, 164592]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 54743.5 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 54743.5 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.753125 | 1 | no | NA | 54743.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54743.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.14947e-07 | 2.05979e-06 | yes | NA | 65735.8 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337443 | 1 | no | 0.277115 | 65735.8 | Computed successfully. Mean diff=65735.8, median diff=-0.0732423. 95% bootstrap CI for mean diff: [-272.123, 197426]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 65735.8 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 65735.8 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534347 | 1 | no | NA | 65735.8 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65735.8 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17511e-07 | 2.05979e-06 | yes | NA | 56413.8 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338216 | 1 | no | 0.276654 | 56413.8 | Computed successfully. Mean diff=56413.8, median diff=0.189211. 95% bootstrap CI for mean diff: [-384, 169645]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 56413.8 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 56413.8 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.70393 | 1 | no | NA | 56413.8 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56413.8 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 8.30769 | 0.0809355 | no | Computed successfully. |
| repeated_measures_anova | 0.997464 | 0.418159 | no | Computed successfully. |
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
