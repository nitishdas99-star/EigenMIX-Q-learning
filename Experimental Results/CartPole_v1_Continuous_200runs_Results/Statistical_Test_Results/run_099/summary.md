# Statistical Summary: run_099.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16158e-07 | 2.06463e-06 | yes | NA | 67197.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337488 | 1 | no | 0.277088 | 67197.6 | Computed successfully. Mean diff=67197.6, median diff=0.458448. 95% bootstrap CI for mean diff: [-317.992, 201845]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67197.6 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67197.6 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.527647 | 1 | no | NA | 67197.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67197.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18518e-07 | 2.06463e-06 | yes | NA | 51116.8 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338482 | 1 | no | 0.276496 | 51116.8 | Computed successfully. Mean diff=51116.8, median diff=-1.568. 95% bootstrap CI for mean diff: [-401.933, 153785]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 51116.8 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 51116.8 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.813819 | 1 | no | NA | 51116.8 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 51116.8 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16271e-07 | 2.06463e-06 | yes | NA | 65446.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337588 | 1 | no | 0.277028 | 65446.3 | Computed successfully. Mean diff=65446.3, median diff=0.0228683. 95% bootstrap CI for mean diff: [-329.198, 196616]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 65446.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 65446.3 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.533247 | 1 | no | NA | 65446.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65446.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18394e-07 | 2.06463e-06 | yes | NA | 53100.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338309 | 1 | no | 0.276599 | 53100.1 | Computed successfully. Mean diff=53100.1, median diff=0.0222405. 95% bootstrap CI for mean diff: [-389.058, 159711]. |
| HetUp-QL | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 53100.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 53100.1 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.735826 | 1 | no | NA | 53100.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 53100.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.104 | 0.0254197 | yes | Computed successfully. |
| repeated_measures_anova | 0.99731 | 0.418239 | no | Computed successfully. |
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
