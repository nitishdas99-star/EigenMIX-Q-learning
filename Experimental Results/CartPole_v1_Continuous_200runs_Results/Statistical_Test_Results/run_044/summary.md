# Statistical Summary: run_044.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20122e-07 | 2.08049e-06 | yes | NA | 44653.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336749 | 1 | no | 0.27753 | 44653.4 | Computed successfully. Mean diff=44653.4, median diff=0.246457. 95% bootstrap CI for mean diff: [-158.854, 133998]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44653.4 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44653.4 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.430657 | 1 | no | NA | 44653.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44653.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.29623e-07 | 2.08049e-06 | yes | NA | 27250.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337924 | 1 | no | 0.276828 | 27250.2 | Computed successfully. Mean diff=27250.2, median diff=-0.063019. 95% bootstrap CI for mean diff: [-225.875, 81945.7]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 27250.2 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 27250.2 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.611839 | 1 | no | NA | 27250.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27250.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21242e-07 | 2.08049e-06 | yes | NA | 41287.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336833 | 1 | no | 0.277479 | 41287.6 | Computed successfully. Mean diff=41287.6, median diff=0.0684822. 95% bootstrap CI for mean diff: [-166.95, 123918]. |
| NASH-QL | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 41287.6 | Computed successfully. |
| NASH-QL | sign_test | 0.266846 | 1 | no | 0.384615 | 41287.6 | Wins=9, losses=4, ties=0. |
| NASH-QL | permutation_test | 0.443956 | 1 | no | NA | 41287.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41287.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.28808e-07 | 2.08049e-06 | yes | NA | 28411.8 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337645 | 1 | no | 0.276995 | 28411.8 | Computed successfully. Mean diff=28411.8, median diff=0.0470511. 95% bootstrap CI for mean diff: [-212.953, 85399.2]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 28411.8 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 28411.8 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.577742 | 1 | no | NA | 28411.8 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28411.8 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.824 | 0.00787849 | yes | Computed successfully. |
| repeated_measures_anova | 1.00124 | 0.416192 | no | Computed successfully. |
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
