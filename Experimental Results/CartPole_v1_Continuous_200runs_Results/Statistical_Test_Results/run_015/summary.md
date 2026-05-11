# Statistical Summary: run_015.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.15992e-07 | 2.06397e-06 | yes | NA | 67838 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337502 | 1 | no | 0.27708 | 67838 | Computed successfully. Mean diff=67838, median diff=0.553086. 95% bootstrap CI for mean diff: [-320.808, 203769]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67838 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67838 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.528747 | 1 | no | NA | 67838 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67838 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.1739e-07 | 2.06397e-06 | yes | NA | 54715.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338396 | 1 | no | 0.276547 | 54715.6 | Computed successfully. Mean diff=54715.6, median diff=-1.54468. 95% bootstrap CI for mean diff: [-403.2, 164582]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 54715.6 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 54715.6 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.813819 | 1 | no | NA | 54715.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54715.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16213e-07 | 2.06397e-06 | yes | NA | 65715.2 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337601 | 1 | no | 0.277021 | 65715.2 | Computed successfully. Mean diff=65715.2, median diff=0.260752. 95% bootstrap CI for mean diff: [-332.689, 197425]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 65715.2 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 65715.2 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.531847 | 1 | no | NA | 65715.2 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65715.2 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17696e-07 | 2.06397e-06 | yes | NA | 56408.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338267 | 1 | no | 0.276624 | 56408.1 | Computed successfully. Mean diff=56408.1, median diff=-0.0143353. 95% bootstrap CI for mean diff: [-391.416, 169642]. |
| HetUp-QL | wilcoxon_signed_rank | 1 | 1 | no | 0.010989 | 56408.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 56408.1 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.743226 | 1 | no | NA | 56408.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56408.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.592 | 0.031553 | yes | Computed successfully. |
| repeated_measures_anova | 0.997064 | 0.418367 | no | Computed successfully. |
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
