# Statistical Summary: run_173.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.2007e-07 | 2.08028e-06 | yes | NA | 44664.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336761 | 1 | no | 0.277522 | 44664.8 | Computed successfully. Mean diff=44664.8, median diff=0.389013. 95% bootstrap CI for mean diff: [-160.42, 134034]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44664.8 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44664.8 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.423058 | 1 | no | NA | 44664.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44664.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.31265e-07 | 2.08028e-06 | yes | NA | 29498.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338403 | 1 | no | 0.276543 | 29498.5 | Computed successfully. Mean diff=29498.5, median diff=0.0462861. 95% bootstrap CI for mean diff: [-305.301, 88783.8]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 29498.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 29498.5 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.606639 | 1 | no | NA | 29498.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 29498.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.23793e-07 | 2.08028e-06 | yes | NA | 41282.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337192 | 1 | no | 0.277265 | 41282.1 | Computed successfully. Mean diff=41282.1, median diff=0.0390851. 95% bootstrap CI for mean diff: [-233.112, 123985]. |
| NASH-QL | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 41282.1 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 41282.1 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.531247 | 1 | no | NA | 41282.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41282.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.29334e-07 | 2.08028e-06 | yes | NA | 29677.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338076 | 1 | no | 0.276737 | 29677.1 | Computed successfully. Mean diff=29677.1, median diff=0.211525. 95% bootstrap CI for mean diff: [-260.609, 89265.7]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 29677.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 29677.1 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.60134 | 1 | no | NA | 29677.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 29677.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.23077 | 0.0555832 | no | Computed successfully. |
| repeated_measures_anova | 1.0003 | 0.416681 | no | Computed successfully. |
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
