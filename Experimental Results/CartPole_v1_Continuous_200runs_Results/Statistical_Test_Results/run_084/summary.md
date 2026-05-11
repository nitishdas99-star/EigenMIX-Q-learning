# Statistical Summary: run_084.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20085e-07 | 2.08034e-06 | yes | NA | 44711.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336753 | 1 | no | 0.277527 | 44711.3 | Computed successfully. Mean diff=44711.3, median diff=0.303864. 95% bootstrap CI for mean diff: [-159.435, 134172]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 44711.3 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44711.3 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.427457 | 1 | no | NA | 44711.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44711.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.27972e-07 | 2.08034e-06 | yes | NA | 27987.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33803 | 1 | no | 0.276765 | 27987.2 | Computed successfully. Mean diff=27987.2, median diff=-0.041673. 95% bootstrap CI for mean diff: [-229.845, 84170]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 27987.2 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 27987.2 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.627537 | 1 | no | NA | 27987.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27987.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21212e-07 | 2.08034e-06 | yes | NA | 41202.2 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336862 | 1 | no | 0.277462 | 41202.2 | Computed successfully. Mean diff=41202.2, median diff=-0.032898. 95% bootstrap CI for mean diff: [-168.873, 123667]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 41202.2 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41202.2 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.455454 | 1 | no | NA | 41202.2 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41202.2 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27838e-07 | 2.08034e-06 | yes | NA | 29100.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337634 | 1 | no | 0.277001 | 29100.1 | Computed successfully. Mean diff=29100.1, median diff=-0.122033. 95% bootstrap CI for mean diff: [-211.552, 87466.9]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 29100.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 29100.1 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.587941 | 1 | no | NA | 29100.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 29100.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 7.488 | 0.11224 | no | Computed successfully. |
| repeated_measures_anova | 1.0011 | 0.416265 | no | Computed successfully. |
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
