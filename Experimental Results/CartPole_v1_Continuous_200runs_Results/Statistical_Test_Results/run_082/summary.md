# Statistical Summary: run_082.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16091e-07 | 2.06436e-06 | yes | NA | 67333.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337505 | 1 | no | 0.277078 | 67333.8 | Computed successfully. Mean diff=67333.8, median diff=0.49619. 95% bootstrap CI for mean diff: [-320.628, 202256]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 67333.8 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67333.8 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.529347 | 1 | no | NA | 67333.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67333.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17663e-07 | 2.06436e-06 | yes | NA | 54710.4 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338443 | 1 | no | 0.276519 | 54710.4 | Computed successfully. Mean diff=54710.4, median diff=-1.568. 95% bootstrap CI for mean diff: [-404.426, 164580]. |
| TPN | wilcoxon_signed_rank | 0.541748 | 1 | no | -0.208791 | 54710.4 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 54710.4 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.845615 | 1 | no | NA | 54710.4 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54710.4 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.1618e-07 | 2.06436e-06 | yes | NA | 65714.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337605 | 1 | no | 0.277018 | 65714.7 | Computed successfully. Mean diff=65714.7, median diff=-0.0426326. 95% bootstrap CI for mean diff: [-333.047, 197424]. |
| NASH-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 65714.7 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 65714.7 | Wins=5, losses=8, ties=0. |
| NASH-QL | permutation_test | 0.534747 | 1 | no | NA | 65714.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65714.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17606e-07 | 2.06436e-06 | yes | NA | 56407.5 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338272 | 1 | no | 0.276621 | 56407.5 | Computed successfully. Mean diff=56407.5, median diff=0.082227. 95% bootstrap CI for mean diff: [-392.414, 169641]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 56407.5 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 56407.5 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.737326 | 1 | no | NA | 56407.5 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56407.5 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 7.936 | 0.0939509 | no | Computed successfully. |
| repeated_measures_anova | 0.99701 | 0.418396 | no | Computed successfully. |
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
