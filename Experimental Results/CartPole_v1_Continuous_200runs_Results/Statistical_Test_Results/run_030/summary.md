# Statistical Summary: run_030.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16117e-07 | 2.06447e-06 | yes | NA | 67267 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337498 | 1 | no | 0.277082 | 67267 | Computed successfully. Mean diff=67267, median diff=0.383211. 95% bootstrap CI for mean diff: [-319.802, 202055]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 67267 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67267 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.528947 | 1 | no | NA | 67267 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67267 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18227e-07 | 2.06447e-06 | yes | NA | 52598.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338488 | 1 | no | 0.276492 | 52598.1 | Computed successfully. Mean diff=52598.1, median diff=-0.102102. 95% bootstrap CI for mean diff: [-404.783, 158240]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | -0.0989011 | 52598.1 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 52598.1 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.831717 | 1 | no | NA | 52598.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 52598.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16445e-07 | 2.06447e-06 | yes | NA | 64479.9 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337606 | 1 | no | 0.277018 | 64479.9 | Computed successfully. Mean diff=64479.9, median diff=0.0663733. 95% bootstrap CI for mean diff: [-331.52, 193718]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 64479.9 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 64479.9 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.533347 | 1 | no | NA | 64479.9 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64479.9 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19089e-07 | 2.06447e-06 | yes | NA | 50586.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338374 | 1 | no | 0.27656 | 50586.2 | Computed successfully. Mean diff=50586.2, median diff=-0.0174784. 95% bootstrap CI for mean diff: [-389.912, 152170]. |
| HetUp-QL | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 50586.2 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 50586.2 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.736226 | 1 | no | NA | 50586.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50586.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.08527 | 0.0590031 | no | Computed successfully. |
| repeated_measures_anova | 0.997233 | 0.418279 | no | Computed successfully. |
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
