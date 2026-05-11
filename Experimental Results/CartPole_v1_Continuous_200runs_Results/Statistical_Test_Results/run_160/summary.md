# Statistical Summary: run_160.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16159e-07 | 2.06464e-06 | yes | NA | 67198.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337483 | 1 | no | 0.277091 | 67198.3 | Computed successfully. Mean diff=67198.3, median diff=0.748272. 95% bootstrap CI for mean diff: [-317.371, 201846]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 67198.3 | Computed successfully. |
| EAC-TD3 | sign_test | 0.266846 | 1 | no | 0.384615 | 67198.3 | Wins=9, losses=4, ties=0. |
| EAC-TD3 | permutation_test | 0.526947 | 1 | no | NA | 67198.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67198.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19532e-07 | 2.06464e-06 | yes | NA | 47555.8 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338583 | 1 | no | 0.276436 | 47555.8 | Computed successfully. Mean diff=47555.8, median diff=-1.568. 95% bootstrap CI for mean diff: [-401.463, 143101]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 47555.8 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 47555.8 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.813819 | 1 | no | NA | 47555.8 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47555.8 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16582e-07 | 2.06464e-06 | yes | NA | 64018 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337604 | 1 | no | 0.277019 | 64018 | Computed successfully. Mean diff=64018, median diff=0.133215. 95% bootstrap CI for mean diff: [-329.85, 192332]. |
| NASH-QL | wilcoxon_signed_rank | 0.30542 | 0.975586 | no | 0.340659 | 64018 | Computed successfully. |
| NASH-QL | sign_test | 0.266846 | 1 | no | 0.384615 | 64018 | Wins=9, losses=4, ties=0. |
| NASH-QL | permutation_test | 0.530947 | 1 | no | NA | 64018 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64018 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19479e-07 | 2.06464e-06 | yes | NA | 50088.8 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338413 | 1 | no | 0.276537 | 50088.8 | Computed successfully. Mean diff=50088.8, median diff=0.312401. 95% bootstrap CI for mean diff: [-388.35, 150683]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 50088.8 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 50088.8 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.723928 | 1 | no | NA | 50088.8 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50088.8 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.232 | 0.0240767 | yes | Computed successfully. |
| repeated_measures_anova | 0.997485 | 0.418148 | no | Computed successfully. |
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
