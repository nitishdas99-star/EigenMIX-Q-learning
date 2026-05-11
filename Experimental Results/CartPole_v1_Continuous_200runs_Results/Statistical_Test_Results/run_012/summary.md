# Statistical Summary: run_012.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20048e-07 | 2.08019e-06 | yes | NA | 44767.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336757 | 1 | no | 0.277524 | 44767.8 | Computed successfully. Mean diff=44767.8, median diff=0.327725. 95% bootstrap CI for mean diff: [-160.106, 134342]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44767.8 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44767.8 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422158 | 1 | no | NA | 44767.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44767.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.27866e-07 | 2.08019e-06 | yes | NA | 28611.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338061 | 1 | no | 0.276746 | 28611.7 | Computed successfully. Mean diff=28611.7, median diff=0.0195674. 95% bootstrap CI for mean diff: [-243.925, 86054.2]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 28611.7 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 28611.7 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.610239 | 1 | no | NA | 28611.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 28611.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21789e-07 | 2.08019e-06 | yes | NA | 42001.9 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336986 | 1 | no | 0.277388 | 42001.9 | Computed successfully. Mean diff=42001.9, median diff=-0.0115492. 95% bootstrap CI for mean diff: [-192.971, 126095]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 42001.9 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 42001.9 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.488051 | 1 | no | NA | 42001.9 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42001.9 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.26061e-07 | 2.08019e-06 | yes | NA | 31466.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337779 | 1 | no | 0.276915 | 31466.4 | Computed successfully. Mean diff=31466.4, median diff=0.137004. 95% bootstrap CI for mean diff: [-230.514, 94592.2]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 31466.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 31466.4 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.582042 | 1 | no | NA | 31466.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31466.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.6308 | 0.0203189 | yes | Computed successfully. |
| repeated_measures_anova | 1.0007 | 0.416473 | no | Computed successfully. |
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
