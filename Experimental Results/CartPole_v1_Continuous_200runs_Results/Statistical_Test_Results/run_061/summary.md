# Statistical Summary: run_061.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16112e-07 | 2.06445e-06 | yes | NA | 67195.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337505 | 1 | no | 0.277078 | 67195.3 | Computed successfully. Mean diff=67195.3, median diff=0.16332. 95% bootstrap CI for mean diff: [-320.53, 201841]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 67195.3 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67195.3 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.531047 | 1 | no | NA | 67195.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67195.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17565e-07 | 2.06445e-06 | yes | NA | 54712.4 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338426 | 1 | no | 0.276529 | 54712.4 | Computed successfully. Mean diff=54712.4, median diff=-1.56799. 95% bootstrap CI for mean diff: [-405.06, 164580]. |
| TPN | wilcoxon_signed_rank | 0.414307 | 1 | no | -0.274725 | 54712.4 | Computed successfully. |
| TPN | sign_test | 0.266846 | 1 | no | -0.384615 | 54712.4 | Wins=4, losses=9, ties=0. |
| TPN | permutation_test | 0.834517 | 1 | no | NA | 54712.4 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54712.4 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16181e-07 | 2.06445e-06 | yes | NA | 65714.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337605 | 1 | no | 0.277018 | 65714.6 | Computed successfully. Mean diff=65714.6, median diff=-0.020488. 95% bootstrap CI for mean diff: [-333.215, 197424]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 65714.6 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 65714.6 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534447 | 1 | no | NA | 65714.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65714.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17397e-07 | 2.06445e-06 | yes | NA | 56412.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338231 | 1 | no | 0.276645 | 56412.1 | Computed successfully. Mean diff=56412.1, median diff=0.0478755. 95% bootstrap CI for mean diff: [-390.788, 169645]. |
| HetUp-QL | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 56412.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 56412.1 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.719328 | 1 | no | NA | 56412.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56412.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.92 | 0.00755481 | yes | Computed successfully. |
| repeated_measures_anova | 0.997036 | 0.418382 | no | Computed successfully. |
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
