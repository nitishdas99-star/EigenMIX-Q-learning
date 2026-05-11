# Statistical Summary: run_092.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16078e-07 | 2.06431e-06 | yes | NA | 67562.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.33749 | 1 | no | 0.277087 | 67562.4 | Computed successfully. Mean diff=67562.4, median diff=0.526363. 95% bootstrap CI for mean diff: [-319.59, 202939]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67562.4 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67562.4 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.521648 | 1 | no | NA | 67562.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67562.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18221e-07 | 2.06431e-06 | yes | NA | 52484 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338366 | 1 | no | 0.276565 | 52484 | Computed successfully. Mean diff=52484, median diff=-0.193528. 95% bootstrap CI for mean diff: [-393.384, 157870]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | -0.0769231 | 52484 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 52484 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.744926 | 1 | no | NA | 52484 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 52484 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16449e-07 | 2.06431e-06 | yes | NA | 64700.2 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337599 | 1 | no | 0.277022 | 64700.2 | Computed successfully. Mean diff=64700.2, median diff=-0.0169284. 95% bootstrap CI for mean diff: [-330.534, 194377]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 64700.2 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 64700.2 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534447 | 1 | no | NA | 64700.2 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64700.2 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18538e-07 | 2.06431e-06 | yes | NA | 53045 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338278 | 1 | no | 0.276617 | 53045 | Computed successfully. Mean diff=53045, median diff=-0.144322. 95% bootstrap CI for mean diff: [-385.148, 159539]. |
| HetUp-QL | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 53045 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 53045 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.70083 | 1 | no | NA | 53045 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 53045 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.6462 | 0.0308422 | yes | Computed successfully. |
| repeated_measures_anova | 0.997276 | 0.418257 | no | Computed successfully. |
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
