# Statistical Summary: run_023.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16028e-07 | 2.06411e-06 | yes | NA | 67839.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.33749 | 1 | no | 0.277087 | 67839.6 | Computed successfully. Mean diff=67839.6, median diff=0.642517. 95% bootstrap CI for mean diff: [-319.219, 203772]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 67839.6 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67839.6 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.528647 | 1 | no | NA | 67839.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67839.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17679e-07 | 2.06411e-06 | yes | NA | 54713.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338414 | 1 | no | 0.276536 | 54713.6 | Computed successfully. Mean diff=54713.6, median diff=-0.0128047. 95% bootstrap CI for mean diff: [-403.172, 164582]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | -0.0549451 | 54713.6 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 54713.6 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.80162 | 1 | no | NA | 54713.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54713.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16283e-07 | 2.06411e-06 | yes | NA | 65714.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337605 | 1 | no | 0.277018 | 65714.7 | Computed successfully. Mean diff=65714.7, median diff=0.0559122. 95% bootstrap CI for mean diff: [-332.529, 197426]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 65714.7 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 65714.7 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.532747 | 1 | no | NA | 65714.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65714.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1752e-07 | 2.06411e-06 | yes | NA | 56412 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338232 | 1 | no | 0.276645 | 56412 | Computed successfully. Mean diff=56412, median diff=-0.0295496. 95% bootstrap CI for mean diff: [-389.014, 169646]. |
| HetUp-QL | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 56412 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 56412 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.728127 | 1 | no | NA | 56412 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56412 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 7.87597 | 0.0962287 | no | Computed successfully. |
| repeated_measures_anova | 0.997093 | 0.418352 | no | Computed successfully. |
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
