# Statistical Summary: run_162.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20165e-07 | 2.08066e-06 | yes | NA | 44232.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336778 | 1 | no | 0.277512 | 44232.6 | Computed successfully. Mean diff=44232.6, median diff=0.528325. 95% bootstrap CI for mean diff: [-161.746, 132741]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44232.6 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44232.6 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.427157 | 1 | no | NA | 44232.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44232.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.2765e-07 | 2.08066e-06 | yes | NA | 28453.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338047 | 1 | no | 0.276755 | 28453.7 | Computed successfully. Mean diff=28453.7, median diff=0.0719756. 95% bootstrap CI for mean diff: [-233.343, 85572.8]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 28453.7 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 28453.7 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.630337 | 1 | no | NA | 28453.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 28453.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.2053e-07 | 2.08066e-06 | yes | NA | 42604.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336897 | 1 | no | 0.277441 | 42604.4 | Computed successfully. Mean diff=42604.4, median diff=-0.0118276. 95% bootstrap CI for mean diff: [-171.927, 127878]. |
| NASH-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 42604.4 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 42604.4 | Wins=5, losses=8, ties=0. |
| NASH-QL | permutation_test | 0.471453 | 1 | no | NA | 42604.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42604.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27091e-07 | 2.08066e-06 | yes | NA | 29643.5 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33778 | 1 | no | 0.276914 | 29643.5 | Computed successfully. Mean diff=29643.5, median diff=0.216326. 95% bootstrap CI for mean diff: [-219.857, 89114.7]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 29643.5 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 29643.5 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.593241 | 1 | no | NA | 29643.5 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 29643.5 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.432 | 0.0337467 | yes | Computed successfully. |
| repeated_measures_anova | 1.00093 | 0.416358 | no | Computed successfully. |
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
