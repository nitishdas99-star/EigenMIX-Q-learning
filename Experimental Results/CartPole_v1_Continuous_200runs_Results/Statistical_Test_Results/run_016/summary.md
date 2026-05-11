# Statistical Summary: run_016.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20024e-07 | 2.0801e-06 | yes | NA | 44811.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336767 | 1 | no | 0.277519 | 44811.3 | Computed successfully. Mean diff=44811.3, median diff=0.250459. 95% bootstrap CI for mean diff: [-160.514, 134474]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 44811.3 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44811.3 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.430757 | 1 | no | NA | 44811.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44811.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.29111e-07 | 2.0801e-06 | yes | NA | 27145.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337865 | 1 | no | 0.276863 | 27145.2 | Computed successfully. Mean diff=27145.2, median diff=0.0840154. 95% bootstrap CI for mean diff: [-220.764, 81621.6]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 27145.2 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 27145.2 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.60214 | 1 | no | NA | 27145.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27145.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21212e-07 | 2.0801e-06 | yes | NA | 41426.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336871 | 1 | no | 0.277456 | 41426.7 | Computed successfully. Mean diff=41426.7, median diff=-0.059773. 95% bootstrap CI for mean diff: [-170.495, 124342]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 41426.7 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41426.7 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.463454 | 1 | no | NA | 41426.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41426.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.29081e-07 | 2.0801e-06 | yes | NA | 28139.5 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337697 | 1 | no | 0.276964 | 28139.5 | Computed successfully. Mean diff=28139.5, median diff=0.0491541. 95% bootstrap CI for mean diff: [-215.36, 84589.1]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 28139.5 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 28139.5 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.589941 | 1 | no | NA | 28139.5 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28139.5 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 6.368 | 0.1733 | no | Computed successfully. |
| repeated_measures_anova | 1.00115 | 0.416241 | no | Computed successfully. |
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
