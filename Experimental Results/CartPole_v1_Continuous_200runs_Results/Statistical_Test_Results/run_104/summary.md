# Statistical Summary: run_104.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16091e-07 | 2.06094e-06 | yes | NA | 67718.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.33748 | 1 | no | 0.277093 | 67718.8 | Computed successfully. Mean diff=67718.8, median diff=0.451054. 95% bootstrap CI for mean diff: [-318.325, 203406]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67718.8 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67718.8 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.518348 | 1 | no | NA | 67718.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67718.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.15781e-07 | 2.06094e-06 | yes | NA | 52871.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338156 | 1 | no | 0.27669 | 52871.5 | Computed successfully. Mean diff=52871.5, median diff=0.0321643. 95% bootstrap CI for mean diff: [-316.924, 158962]. |
| TPN | wilcoxon_signed_rank | 1 | 1 | no | -0.010989 | 52871.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 52871.5 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.80052 | 1 | no | NA | 52871.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 52871.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.15236e-07 | 2.06094e-06 | yes | NA | 64574.8 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337447 | 1 | no | 0.277113 | 64574.8 | Computed successfully. Mean diff=64574.8, median diff=-0.137055. 95% bootstrap CI for mean diff: [-271.058, 193943]. |
| NASH-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 64574.8 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 64574.8 | Wins=5, losses=8, ties=0. |
| NASH-QL | permutation_test | 0.534747 | 1 | no | NA | 64574.8 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64574.8 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17071e-07 | 2.06094e-06 | yes | NA | 53585.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338016 | 1 | no | 0.276773 | 53585.4 | Computed successfully. Mean diff=53585.4, median diff=0.073226. 95% bootstrap CI for mean diff: [-321.537, 161087]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 53585.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 53585.4 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.666333 | 1 | no | NA | 53585.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 53585.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 5.04615 | 0.282595 | no | Computed successfully. |
| repeated_measures_anova | 0.997697 | 0.418038 | no | Computed successfully. |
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
