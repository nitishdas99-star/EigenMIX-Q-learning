# Statistical Summary: run_122.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20069e-07 | 2.08028e-06 | yes | NA | 44726.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336755 | 1 | no | 0.277526 | 44726.4 | Computed successfully. Mean diff=44726.4, median diff=0.481313. 95% bootstrap CI for mean diff: [-159.818, 134217]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44726.4 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44726.4 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.424158 | 1 | no | NA | 44726.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44726.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.26838e-07 | 2.08028e-06 | yes | NA | 29370.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337809 | 1 | no | 0.276896 | 29370.6 | Computed successfully. Mean diff=29370.6, median diff=0.0334201. 95% bootstrap CI for mean diff: [-221.054, 88298.8]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 29370.6 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 29370.6 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.593941 | 1 | no | NA | 29370.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 29370.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20901e-07 | 2.08028e-06 | yes | NA | 42156.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336863 | 1 | no | 0.277461 | 42156.6 | Computed successfully. Mean diff=42156.6, median diff=-0.0450021. 95% bootstrap CI for mean diff: [-168.89, 126529]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 42156.6 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 42156.6 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.455554 | 1 | no | NA | 42156.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42156.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25958e-07 | 2.08028e-06 | yes | NA | 31276.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337651 | 1 | no | 0.276991 | 31276.3 | Computed successfully. Mean diff=31276.3, median diff=0.0205307. 95% bootstrap CI for mean diff: [-214.251, 94001.3]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 31276.3 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 31276.3 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.585941 | 1 | no | NA | 31276.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31276.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 6.592 | 0.159085 | no | Computed successfully. |
| repeated_measures_anova | 1.00091 | 0.416365 | no | Computed successfully. |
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
