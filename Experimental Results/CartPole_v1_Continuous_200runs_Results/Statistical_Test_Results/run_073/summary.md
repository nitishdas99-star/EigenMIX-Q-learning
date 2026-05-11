# Statistical Summary: run_073.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16135e-07 | 2.06454e-06 | yes | NA | 67196.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337497 | 1 | no | 0.277083 | 67196.4 | Computed successfully. Mean diff=67196.4, median diff=0.301771. 95% bootstrap CI for mean diff: [-319.496, 201843]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 67196.4 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67196.4 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.530647 | 1 | no | NA | 67196.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67196.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19591e-07 | 2.06454e-06 | yes | NA | 47554.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33862 | 1 | no | 0.276414 | 47554.7 | Computed successfully. Mean diff=47554.7, median diff=-1.568. 95% bootstrap CI for mean diff: [-404.343, 143104]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 47554.7 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 47554.7 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.813819 | 1 | no | NA | 47554.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47554.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16197e-07 | 2.06454e-06 | yes | NA | 65715.9 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337595 | 1 | no | 0.277024 | 65715.9 | Computed successfully. Mean diff=65715.9, median diff=0.0202023. 95% bootstrap CI for mean diff: [-330.937, 197426]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 65715.9 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 65715.9 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.532447 | 1 | no | NA | 65715.9 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65715.9 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19183e-07 | 2.06454e-06 | yes | NA | 50137.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338391 | 1 | no | 0.27655 | 50137.1 | Computed successfully. Mean diff=50137.1, median diff=0.0631829. 95% bootstrap CI for mean diff: [-390.572, 150822]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 50137.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 50137.1 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.744526 | 1 | no | NA | 50137.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50137.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.968 | 0.0175908 | yes | Computed successfully. |
| repeated_measures_anova | 0.997514 | 0.418132 | no | Computed successfully. |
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
