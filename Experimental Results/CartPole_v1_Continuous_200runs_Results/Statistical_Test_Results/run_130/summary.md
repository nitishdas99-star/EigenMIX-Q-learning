# Statistical Summary: run_130.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16005e-07 | 2.06402e-06 | yes | NA | 67788.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337503 | 1 | no | 0.277079 | 67788.5 | Computed successfully. Mean diff=67788.5, median diff=0.20276. 95% bootstrap CI for mean diff: [-320.877, 203621]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67788.5 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67788.5 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.527447 | 1 | no | NA | 67788.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67788.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18025e-07 | 2.06402e-06 | yes | NA | 52283 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338448 | 1 | no | 0.276516 | 52283 | Computed successfully. Mean diff=52283, median diff=-0.0533189. 95% bootstrap CI for mean diff: [-401.961, 157283]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | -0.142857 | 52283 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 52283 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.810419 | 1 | no | NA | 52283 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 52283 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16492e-07 | 2.06402e-06 | yes | NA | 64237.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337618 | 1 | no | 0.27701 | 64237.1 | Computed successfully. Mean diff=64237.1, median diff=0.0303219. 95% bootstrap CI for mean diff: [-333.252, 192992]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 64237.1 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 64237.1 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.532647 | 1 | no | NA | 64237.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64237.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1808e-07 | 2.06402e-06 | yes | NA | 54449.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338319 | 1 | no | 0.276593 | 54449.9 | Computed successfully. Mean diff=54449.9, median diff=0.12187. 95% bootstrap CI for mean diff: [-392.851, 163769]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 54449.9 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 54449.9 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.751325 | 1 | no | NA | 54449.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 54449.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 14.304 | 0.00638543 | yes | Computed successfully. |
| repeated_measures_anova | 0.997127 | 0.418334 | no | Computed successfully. |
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
