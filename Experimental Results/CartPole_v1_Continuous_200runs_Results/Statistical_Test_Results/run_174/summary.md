# Statistical Summary: run_174.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.2007e-07 | 2.08028e-06 | yes | NA | 44576.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336773 | 1 | no | 0.277515 | 44576.5 | Computed successfully. Mean diff=44576.5, median diff=0.700998. 95% bootstrap CI for mean diff: [-161.285, 133771]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44576.5 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44576.5 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.421758 | 1 | no | NA | 44576.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44576.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28185e-07 | 2.08028e-06 | yes | NA | 27830.9 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337935 | 1 | no | 0.276822 | 27830.9 | Computed successfully. Mean diff=27830.9, median diff=0.0578286. 95% bootstrap CI for mean diff: [-224.262, 83687.8]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 27830.9 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 27830.9 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.60274 | 1 | no | NA | 27830.9 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27830.9 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20778e-07 | 2.08028e-06 | yes | NA | 42301 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336897 | 1 | no | 0.277441 | 42301 | Computed successfully. Mean diff=42301, median diff=0.11929. 95% bootstrap CI for mean diff: [-172.013, 126968]. |
| NASH-QL | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 42301 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 42301 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.459354 | 1 | no | NA | 42301 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42301 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25091e-07 | 2.08028e-06 | yes | NA | 32406 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337566 | 1 | no | 0.277042 | 32406 | Computed successfully. Mean diff=32406, median diff=0.0819723. 95% bootstrap CI for mean diff: [-209.598, 97381]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 32406 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 32406 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.586141 | 1 | no | NA | 32406 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32406 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.912 | 0.027571 | yes | Computed successfully. |
| repeated_measures_anova | 1.00087 | 0.416385 | no | Computed successfully. |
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
