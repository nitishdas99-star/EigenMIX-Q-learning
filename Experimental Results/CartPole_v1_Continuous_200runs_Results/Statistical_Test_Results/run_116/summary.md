# Statistical Summary: run_116.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20047e-07 | 2.08019e-06 | yes | NA | 44663.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336773 | 1 | no | 0.277515 | 44663.7 | Computed successfully. Mean diff=44663.7, median diff=0.422997. 95% bootstrap CI for mean diff: [-161.204, 134032]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44663.7 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44663.7 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.423158 | 1 | no | NA | 44663.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44663.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.31232e-07 | 2.08019e-06 | yes | NA | 24641.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337881 | 1 | no | 0.276854 | 24641.1 | Computed successfully. Mean diff=24641.1, median diff=0.0756992. 95% bootstrap CI for mean diff: [-215.203, 74099.2]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 24641.1 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 24641.1 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.589941 | 1 | no | NA | 24641.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 24641.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20835e-07 | 2.08019e-06 | yes | NA | 42003 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336876 | 1 | no | 0.277453 | 42003 | Computed successfully. Mean diff=42003, median diff=0.0733409. 95% bootstrap CI for mean diff: [-170.794, 126071]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 42003 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 42003 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.463154 | 1 | no | NA | 42003 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42003 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.26048e-07 | 2.08019e-06 | yes | NA | 31051.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33755 | 1 | no | 0.277051 | 31051.3 | Computed successfully. Mean diff=31051.3, median diff=0.147698. 95% bootstrap CI for mean diff: [-207.327, 93311.1]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 31051.3 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 31051.3 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.577942 | 1 | no | NA | 31051.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31051.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 7.904 | 0.0951588 | no | Computed successfully. |
| repeated_measures_anova | 1.00113 | 0.416251 | no | Computed successfully. |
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
