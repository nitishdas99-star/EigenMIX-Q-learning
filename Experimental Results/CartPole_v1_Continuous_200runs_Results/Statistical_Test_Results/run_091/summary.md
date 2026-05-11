# Statistical Summary: run_091.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16053e-07 | 2.06421e-06 | yes | NA | 67840.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337483 | 1 | no | 0.277091 | 67840.6 | Computed successfully. Mean diff=67840.6, median diff=0.185228. 95% bootstrap CI for mean diff: [-317.843, 203774]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 67840.6 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67840.6 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.528747 | 1 | no | NA | 67840.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67840.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17453e-07 | 2.06421e-06 | yes | NA | 54719 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338364 | 1 | no | 0.276566 | 54719 | Computed successfully. Mean diff=54719, median diff=-1.56796. 95% bootstrap CI for mean diff: [-401.114, 164588]. |
| TPN | wilcoxon_signed_rank | 0.454834 | 1 | no | -0.252747 | 54719 | Computed successfully. |
| TPN | sign_test | 0.266846 | 1 | no | -0.384615 | 54719 | Wins=4, losses=9, ties=0. |
| TPN | permutation_test | 0.815218 | 1 | no | NA | 54719 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54719 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16272e-07 | 2.06421e-06 | yes | NA | 65716 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337595 | 1 | no | 0.277024 | 65716 | Computed successfully. Mean diff=65716, median diff=0.070247. 95% bootstrap CI for mean diff: [-330.016, 197428]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 65716 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 65716 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.533047 | 1 | no | NA | 65716 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65716 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1767e-07 | 2.06421e-06 | yes | NA | 56410 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33825 | 1 | no | 0.276634 | 56410 | Computed successfully. Mean diff=56410, median diff=0.0178771. 95% bootstrap CI for mean diff: [-389.443, 169644]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 56410 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 56410 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.744126 | 1 | no | NA | 56410 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56410 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 15.2 | 0.00430388 | yes | Computed successfully. |
| repeated_measures_anova | 0.997131 | 0.418332 | no | Computed successfully. |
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
