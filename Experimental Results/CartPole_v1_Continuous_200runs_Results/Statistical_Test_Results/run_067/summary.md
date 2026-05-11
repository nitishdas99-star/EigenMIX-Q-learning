# Statistical Summary: run_067.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20121e-07 | 2.08048e-06 | yes | NA | 44515 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336763 | 1 | no | 0.277521 | 44515 | Computed successfully. Mean diff=44515, median diff=0.271032. 95% bootstrap CI for mean diff: [-160.629, 133585]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44515 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44515 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422458 | 1 | no | NA | 44515 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44515 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28153e-07 | 2.08048e-06 | yes | NA | 27629.8 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33781 | 1 | no | 0.276896 | 27629.8 | Computed successfully. Mean diff=27629.8, median diff=0.015093. 95% bootstrap CI for mean diff: [-215.649, 83068.2]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 27629.8 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 27629.8 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.585641 | 1 | no | NA | 27629.8 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27629.8 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20792e-07 | 2.08048e-06 | yes | NA | 42028.8 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336875 | 1 | no | 0.277454 | 42028.8 | Computed successfully. Mean diff=42028.8, median diff=-0.00273942. 95% bootstrap CI for mean diff: [-170.579, 126148]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 42028.8 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 42028.8 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.463554 | 1 | no | NA | 42028.8 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42028.8 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.24804e-07 | 2.08048e-06 | yes | NA | 32818.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337545 | 1 | no | 0.277054 | 32818.1 | Computed successfully. Mean diff=32818.1, median diff=-0.0268773. 95% bootstrap CI for mean diff: [-208.174, 98614.6]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 32818.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 32818.1 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.578242 | 1 | no | NA | 32818.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32818.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.8 | 0.0122955 | yes | Computed successfully. |
| repeated_measures_anova | 1.0009 | 0.41637 | no | Computed successfully. |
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
