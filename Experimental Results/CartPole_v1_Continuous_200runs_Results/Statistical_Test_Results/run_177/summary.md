# Statistical Summary: run_177.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20073e-07 | 2.08029e-06 | yes | NA | 44719.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.33676 | 1 | no | 0.277523 | 44719.5 | Computed successfully. Mean diff=44719.5, median diff=0.624772. 95% bootstrap CI for mean diff: [-159.989, 134198]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 44719.5 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44719.5 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.430757 | 1 | no | NA | 44719.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44719.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.2946e-07 | 2.08029e-06 | yes | NA | 26484.4 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337862 | 1 | no | 0.276865 | 26484.4 | Computed successfully. Mean diff=26484.4, median diff=0.0672325. 95% bootstrap CI for mean diff: [-217.541, 79634.8]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 26484.4 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 26484.4 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.60374 | 1 | no | NA | 26484.4 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 26484.4 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20748e-07 | 2.08029e-06 | yes | NA | 42448.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336869 | 1 | no | 0.277457 | 42448.6 | Computed successfully. Mean diff=42448.6, median diff=-0.057544. 95% bootstrap CI for mean diff: [-169.293, 127406]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 42448.6 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 42448.6 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.455554 | 1 | no | NA | 42448.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42448.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.26668e-07 | 2.08029e-06 | yes | NA | 30833 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337643 | 1 | no | 0.276996 | 30833 | Computed successfully. Mean diff=30833, median diff=-0.013692. 95% bootstrap CI for mean diff: [-214.743, 92670.8]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 30833 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 30833 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.590741 | 1 | no | NA | 30833 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 30833 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 7.968 | 0.0927575 | no | Computed successfully. |
| repeated_measures_anova | 1.00109 | 0.416273 | no | Computed successfully. |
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
