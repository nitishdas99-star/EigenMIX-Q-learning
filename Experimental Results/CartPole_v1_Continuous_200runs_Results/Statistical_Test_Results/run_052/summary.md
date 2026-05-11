# Statistical Summary: run_052.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.15997e-07 | 2.06399e-06 | yes | NA | 67838.1 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337501 | 1 | no | 0.27708 | 67838.1 | Computed successfully. Mean diff=67838.1, median diff=0.381636. 95% bootstrap CI for mean diff: [-320.792, 203769]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 67838.1 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67838.1 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.526147 | 1 | no | NA | 67838.1 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67838.1 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17862e-07 | 2.06399e-06 | yes | NA | 54722.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338336 | 1 | no | 0.276583 | 54722.1 | Computed successfully. Mean diff=54722.1, median diff=0.211572. 95% bootstrap CI for mean diff: [-396.542, 164591]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 54722.1 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 54722.1 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.760424 | 1 | no | NA | 54722.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54722.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16226e-07 | 2.06399e-06 | yes | NA | 65716.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337594 | 1 | no | 0.277025 | 65716.1 | Computed successfully. Mean diff=65716.1, median diff=0.0141209. 95% bootstrap CI for mean diff: [-331.583, 197425]. |
| NASH-QL | wilcoxon_signed_rank | 0.541748 | 1 | no | 0.208791 | 65716.1 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 65716.1 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.533147 | 1 | no | NA | 65716.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65716.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17657e-07 | 2.06399e-06 | yes | NA | 56405.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338293 | 1 | no | 0.276608 | 56405.2 | Computed successfully. Mean diff=56405.2, median diff=0.151132. 95% bootstrap CI for mean diff: [-393.792, 169639]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 56405.2 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 56405.2 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.758724 | 1 | no | NA | 56405.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56405.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 6.4 | 0.171201 | no | Computed successfully. |
| repeated_measures_anova | 0.997088 | 0.418355 | no | Computed successfully. |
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
