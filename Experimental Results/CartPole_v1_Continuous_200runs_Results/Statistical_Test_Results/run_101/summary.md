# Statistical Summary: run_101.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16151e-07 | 2.0646e-06 | yes | NA | 67197 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337492 | 1 | no | 0.277086 | 67197 | Computed successfully. Mean diff=67197, median diff=0.462329. 95% bootstrap CI for mean diff: [-318.78, 201844]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 67197 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67197 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.530047 | 1 | no | NA | 67197 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67197 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17517e-07 | 2.0646e-06 | yes | NA | 54698.4 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338391 | 1 | no | 0.27655 | 54698.4 | Computed successfully. Mean diff=54698.4, median diff=-1.568. 95% bootstrap CI for mean diff: [-402.129, 164531]. |
| TPN | wilcoxon_signed_rank | 0.414307 | 1 | no | -0.274725 | 54698.4 | Computed successfully. |
| TPN | sign_test | 0.266846 | 1 | no | -0.384615 | 54698.4 | Wins=4, losses=9, ties=0. |
| TPN | permutation_test | 0.815318 | 1 | no | NA | 54698.4 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54698.4 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16269e-07 | 2.0646e-06 | yes | NA | 65714 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337602 | 1 | no | 0.27702 | 65714 | Computed successfully. Mean diff=65714, median diff=-0.0777293. 95% bootstrap CI for mean diff: [-330.901, 197423]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 65714 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 65714 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534447 | 1 | no | NA | 65714 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65714 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1913e-07 | 2.0646e-06 | yes | NA | 50207.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338372 | 1 | no | 0.276562 | 50207.9 | Computed successfully. Mean diff=50207.9, median diff=-0.0128749. 95% bootstrap CI for mean diff: [-389.563, 151032]. |
| HetUp-QL | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 50207.9 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 50207.9 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.735526 | 1 | no | NA | 50207.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50207.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.64 | 0.0131756 | yes | Computed successfully. |
| repeated_measures_anova | 0.997242 | 0.418275 | no | Computed successfully. |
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
