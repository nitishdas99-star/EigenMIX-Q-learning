# Statistical Summary: run_153.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16115e-07 | 2.05546e-06 | yes | NA | 67641.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337476 | 1 | no | 0.277095 | 67641.8 | Computed successfully. Mean diff=67641.8, median diff=0.459224. 95% bootstrap CI for mean diff: [-317.419, 203174]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 67641.8 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67641.8 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.516448 | 1 | no | NA | 67641.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67641.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.15781e-07 | 2.05546e-06 | yes | NA | 51085.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338102 | 1 | no | 0.276722 | 51085.1 | Computed successfully. Mean diff=51085.1, median diff=0.0925086. 95% bootstrap CI for mean diff: [-285.593, 153575]. |
| TPN | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 51085.1 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 51085.1 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.79582 | 1 | no | NA | 51085.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 51085.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.13866e-07 | 2.05546e-06 | yes | NA | 64869.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337271 | 1 | no | 0.277218 | 64869.4 | Computed successfully. Mean diff=64869.4, median diff=-0.0583724. 95% bootstrap CI for mean diff: [-206.58, 194761]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 64869.4 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 64869.4 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534447 | 1 | no | NA | 64869.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64869.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19291e-07 | 2.05546e-06 | yes | NA | 51275.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338264 | 1 | no | 0.276626 | 51275.4 | Computed successfully. Mean diff=51275.4, median diff=0.114727. 95% bootstrap CI for mean diff: [-376.777, 154217]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 51275.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 51275.4 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.675232 | 1 | no | NA | 51275.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 51275.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.5692 | 0.0208593 | yes | Computed successfully. |
| repeated_measures_anova | 0.998062 | 0.417847 | no | Computed successfully. |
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
