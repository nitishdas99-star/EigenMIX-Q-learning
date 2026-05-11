# Statistical Summary: run_020.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20169e-07 | 2.08067e-06 | yes | NA | 44314.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336767 | 1 | no | 0.277519 | 44314.6 | Computed successfully. Mean diff=44314.6, median diff=0.437632. 95% bootstrap CI for mean diff: [-161.06, 132985]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44314.6 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44314.6 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422158 | 1 | no | NA | 44314.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44314.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28341e-07 | 2.08067e-06 | yes | NA | 27253.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337974 | 1 | no | 0.276799 | 27253.7 | Computed successfully. Mean diff=27253.7, median diff=0.151584. 95% bootstrap CI for mean diff: [-225.425, 81960.3]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 27253.7 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 27253.7 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.607539 | 1 | no | NA | 27253.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27253.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21189e-07 | 2.08067e-06 | yes | NA | 41184 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336879 | 1 | no | 0.277452 | 41184 | Computed successfully. Mean diff=41184, median diff=0.00499405. 95% bootstrap CI for mean diff: [-171.532, 123615]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 41184 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 41184 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.461854 | 1 | no | NA | 41184 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41184 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25931e-07 | 2.08067e-06 | yes | NA | 31625.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337636 | 1 | no | 0.277 | 31625.1 | Computed successfully. Mean diff=31625.1, median diff=0.0391777. 95% bootstrap CI for mean diff: [-214.815, 95047.2]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 31625.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 31625.1 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.586041 | 1 | no | NA | 31625.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31625.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.136 | 0.0250773 | yes | Computed successfully. |
| repeated_measures_anova | 1.00093 | 0.416353 | no | Computed successfully. |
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
