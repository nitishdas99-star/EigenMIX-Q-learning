# Statistical Summary: run_081.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16044e-07 | 2.06418e-06 | yes | NA | 67713.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337492 | 1 | no | 0.277086 | 67713.8 | Computed successfully. Mean diff=67713.8, median diff=0.584856. 95% bootstrap CI for mean diff: [-320.058, 203394]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67713.8 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67713.8 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.520148 | 1 | no | NA | 67713.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67713.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18138e-07 | 2.06418e-06 | yes | NA | 54219.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338382 | 1 | no | 0.276555 | 54219.3 | Computed successfully. Mean diff=54219.3, median diff=0.0393099. 95% bootstrap CI for mean diff: [-394.224, 163089]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 54219.3 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 54219.3 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.784022 | 1 | no | NA | 54219.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54219.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16227e-07 | 2.06418e-06 | yes | NA | 65161.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337591 | 1 | no | 0.277027 | 65161.5 | Computed successfully. Mean diff=65161.5, median diff=0.0908922. 95% bootstrap CI for mean diff: [-327.773, 195759]. |
| NASH-QL | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 65161.5 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 65161.5 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.531447 | 1 | no | NA | 65161.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65161.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18355e-07 | 2.06418e-06 | yes | NA | 54552.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338182 | 1 | no | 0.276674 | 54552.7 | Computed successfully. Mean diff=54552.7, median diff=0.164113. 95% bootstrap CI for mean diff: [-377.626, 164047]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 54552.7 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 54552.7 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.662434 | 1 | no | NA | 54552.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 54552.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.7692 | 0.0292837 | yes | Computed successfully. |
| repeated_measures_anova | 0.997213 | 0.41829 | no | Computed successfully. |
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
