# Statistical Summary: run_127.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.15997e-07 | 2.06399e-06 | yes | NA | 67838 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337502 | 1 | no | 0.27708 | 67838 | Computed successfully. Mean diff=67838, median diff=0.350004. 95% bootstrap CI for mean diff: [-320.841, 203769]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 67838 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67838 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.528947 | 1 | no | NA | 67838 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67838 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17335e-07 | 2.06399e-06 | yes | NA | 54719.4 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338361 | 1 | no | 0.276568 | 54719.4 | Computed successfully. Mean diff=54719.4, median diff=-0.217583. 95% bootstrap CI for mean diff: [-399.903, 164587]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | -0.0769231 | 54719.4 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 54719.4 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.776122 | 1 | no | NA | 54719.4 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54719.4 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16293e-07 | 2.06399e-06 | yes | NA | 65714.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337605 | 1 | no | 0.277018 | 65714.7 | Computed successfully. Mean diff=65714.7, median diff=-0.0865811. 95% bootstrap CI for mean diff: [-331.397, 197424]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 65714.7 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 65714.7 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534447 | 1 | no | NA | 65714.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65714.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1781e-07 | 2.06399e-06 | yes | NA | 56406.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338283 | 1 | no | 0.276614 | 56406.2 | Computed successfully. Mean diff=56406.2, median diff=-0.0187305. 95% bootstrap CI for mean diff: [-391.799, 169640]. |
| HetUp-QL | wilcoxon_signed_rank | 1 | 1 | no | 0.010989 | 56406.2 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 56406.2 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.753125 | 1 | no | NA | 56406.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56406.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 6.70769 | 0.152166 | no | Computed successfully. |
| repeated_measures_anova | 0.997065 | 0.418367 | no | Computed successfully. |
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
