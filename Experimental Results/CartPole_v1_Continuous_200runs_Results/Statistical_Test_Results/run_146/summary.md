# Statistical Summary: run_146.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20074e-07 | 2.0803e-06 | yes | NA | 44841.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336743 | 1 | no | 0.277533 | 44841.3 | Computed successfully. Mean diff=44841.3, median diff=0.346908. 95% bootstrap CI for mean diff: [-158, 134560]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44841.3 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44841.3 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.424358 | 1 | no | NA | 44841.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44841.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28433e-07 | 2.0803e-06 | yes | NA | 30029.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337951 | 1 | no | 0.276812 | 30029.3 | Computed successfully. Mean diff=30029.3, median diff=-0.00372228. 95% bootstrap CI for mean diff: [-248.752, 90305.3]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 30029.3 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 30029.3 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.60364 | 1 | no | NA | 30029.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30029.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.23732e-07 | 2.0803e-06 | yes | NA | 42657.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337199 | 1 | no | 0.277261 | 42657.7 | Computed successfully. Mean diff=42657.7, median diff=0.0321616. 95% bootstrap CI for mean diff: [-241.775, 128116]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 42657.7 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 42657.7 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.532747 | 1 | no | NA | 42657.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42657.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.31968e-07 | 2.0803e-06 | yes | NA | 28652.6 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338016 | 1 | no | 0.276773 | 28652.6 | Computed successfully. Mean diff=28652.6, median diff=-0.0198911. 95% bootstrap CI for mean diff: [-268.412, 86186.6]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 28652.6 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 28652.6 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.578242 | 1 | no | NA | 28652.6 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28652.6 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.2615 | 0.0237767 | yes | Computed successfully. |
| repeated_measures_anova | 1.00041 | 0.416626 | no | Computed successfully. |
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
