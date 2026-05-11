# Statistical Summary: run_157.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16081e-07 | 2.05696e-06 | yes | NA | 67547.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337495 | 1 | no | 0.277084 | 67547.6 | Computed successfully. Mean diff=67547.6, median diff=0.67564. 95% bootstrap CI for mean diff: [-319.87, 202896]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67547.6 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67547.6 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.524048 | 1 | no | NA | 67547.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67547.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17217e-07 | 2.05696e-06 | yes | NA | 54060.8 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338278 | 1 | no | 0.276617 | 54060.8 | Computed successfully. Mean diff=54060.8, median diff=0.150344. 95% bootstrap CI for mean diff: [-369.151, 162581]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 54060.8 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 54060.8 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.771323 | 1 | no | NA | 54060.8 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54060.8 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.14239e-07 | 2.05696e-06 | yes | NA | 64203 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33733 | 1 | no | 0.277182 | 64203 | Computed successfully. Mean diff=64203, median diff=0.0393301. 95% bootstrap CI for mean diff: [-223.48, 192780]. |
| NASH-QL | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 64203 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 64203 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.531947 | 1 | no | NA | 64203 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64203 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17092e-07 | 2.05696e-06 | yes | NA | 50176.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338082 | 1 | no | 0.276734 | 50176.1 | Computed successfully. Mean diff=50176.1, median diff=-0.0128076. 95% bootstrap CI for mean diff: [-307.944, 150852]. |
| HetUp-QL | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 50176.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 50176.1 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.694431 | 1 | no | NA | 50176.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50176.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.3231 | 0.0231633 | yes | Computed successfully. |
| repeated_measures_anova | 0.997791 | 0.417988 | no | Computed successfully. |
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
