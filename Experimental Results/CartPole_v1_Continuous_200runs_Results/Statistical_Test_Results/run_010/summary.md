# Statistical Summary: run_010.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.2001e-07 | 2.08004e-06 | yes | NA | 44712.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336778 | 1 | no | 0.277512 | 44712.8 | Computed successfully. Mean diff=44712.8, median diff=0.495356. 95% bootstrap CI for mean diff: [-161.35, 134181]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44712.8 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44712.8 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426157 | 1 | no | NA | 44712.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44712.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.27623e-07 | 2.08004e-06 | yes | NA | 27127.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338006 | 1 | no | 0.276779 | 27127.6 | Computed successfully. Mean diff=27127.6, median diff=0.0644266. 95% bootstrap CI for mean diff: [-224.009, 81583.5]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 27127.6 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 27127.6 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.60124 | 1 | no | NA | 27127.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27127.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21059e-07 | 2.08004e-06 | yes | NA | 41489 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336883 | 1 | no | 0.277449 | 41489 | Computed successfully. Mean diff=41489, median diff=0.0936737. 95% bootstrap CI for mean diff: [-170.969, 124531]. |
| NASH-QL | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 41489 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41489 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.467153 | 1 | no | NA | 41489 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41489 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.28335e-07 | 2.08004e-06 | yes | NA | 28696.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337728 | 1 | no | 0.276945 | 28696.4 | Computed successfully. Mean diff=28696.4, median diff=0.109001. 95% bootstrap CI for mean diff: [-217.512, 86265.6]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 28696.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 28696.4 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.593541 | 1 | no | NA | 28696.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28696.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.48 | 0.014117 | yes | Computed successfully. |
| repeated_measures_anova | 1.00109 | 0.416274 | no | Computed successfully. |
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
