# Statistical Summary: run_166.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20049e-07 | 2.08019e-06 | yes | NA | 44716.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336766 | 1 | no | 0.277519 | 44716.5 | Computed successfully. Mean diff=44716.5, median diff=0.425028. 95% bootstrap CI for mean diff: [-160.584, 134190]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44716.5 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44716.5 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.426757 | 1 | no | NA | 44716.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44716.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.25488e-07 | 2.08019e-06 | yes | NA | 30661.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337914 | 1 | no | 0.276834 | 30661.3 | Computed successfully. Mean diff=30661.3, median diff=-0.0296463. 95% bootstrap CI for mean diff: [-226.339, 92186.4]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 30661.3 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 30661.3 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.627037 | 1 | no | NA | 30661.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30661.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20965e-07 | 2.08019e-06 | yes | NA | 41891.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336877 | 1 | no | 0.277453 | 41891.7 | Computed successfully. Mean diff=41891.7, median diff=-0.0812357. 95% bootstrap CI for mean diff: [-170.25, 125737]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 41891.7 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41891.7 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.463454 | 1 | no | NA | 41891.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41891.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.24923e-07 | 2.08019e-06 | yes | NA | 32765.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337704 | 1 | no | 0.276959 | 32765.2 | Computed successfully. Mean diff=32765.2, median diff=0.0910529. 95% bootstrap CI for mean diff: [-219.681, 98479.8]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 32765.2 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 32765.2 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.60344 | 1 | no | NA | 32765.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32765.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.376 | 0.0523585 | no | Computed successfully. |
| repeated_measures_anova | 1.00066 | 0.416496 | no | Computed successfully. |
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
