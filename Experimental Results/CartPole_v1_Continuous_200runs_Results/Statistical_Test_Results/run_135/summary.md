# Statistical Summary: run_135.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16026e-07 | 2.06411e-06 | yes | NA | 67749.1 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337497 | 1 | no | 0.277083 | 67749.1 | Computed successfully. Mean diff=67749.1, median diff=0.2438. 95% bootstrap CI for mean diff: [-319.899, 203501]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 67749.1 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67749.1 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.529447 | 1 | no | NA | 67749.1 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67749.1 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18579e-07 | 2.06411e-06 | yes | NA | 50536.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338448 | 1 | no | 0.276516 | 50536.3 | Computed successfully. Mean diff=50536.3, median diff=-0.102513. 95% bootstrap CI for mean diff: [-397.564, 152034]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | -0.0769231 | 50536.3 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 50536.3 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.785121 | 1 | no | NA | 50536.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 50536.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16505e-07 | 2.06411e-06 | yes | NA | 64062.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33761 | 1 | no | 0.277015 | 64062.4 | Computed successfully. Mean diff=64062.4, median diff=-0.0446399. 95% bootstrap CI for mean diff: [-331.459, 192465]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 64062.4 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 64062.4 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534147 | 1 | no | NA | 64062.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64062.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18648e-07 | 2.06411e-06 | yes | NA | 52614.6 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338337 | 1 | no | 0.276582 | 52614.6 | Computed successfully. Mean diff=52614.6, median diff=-0.0841586. 95% bootstrap CI for mean diff: [-389.73, 158258]. |
| HetUp-QL | wilcoxon_signed_rank | 0.946045 | 1 | no | -0.032967 | 52614.6 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 52614.6 | Wins=5, losses=8, ties=0. |
| HetUp-QL | permutation_test | 0.732527 | 1 | no | NA | 52614.6 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 52614.6 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.024 | 0.0111591 | yes | Computed successfully. |
| repeated_measures_anova | 0.997285 | 0.418252 | no | Computed successfully. |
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
