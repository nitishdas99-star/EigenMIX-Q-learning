# Statistical Summary: run_053.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20023e-07 | 2.08009e-06 | yes | NA | 44673.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336781 | 1 | no | 0.27751 | 44673.7 | Computed successfully. Mean diff=44673.7, median diff=0.14724. 95% bootstrap CI for mean diff: [-161.969, 134064]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 44673.7 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44673.7 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.426757 | 1 | no | NA | 44673.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44673.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.32063e-07 | 2.08009e-06 | yes | NA | 30210.9 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338553 | 1 | no | 0.276453 | 30210.9 | Computed successfully. Mean diff=30210.9, median diff=0.0503595. 95% bootstrap CI for mean diff: [-338.821, 90951.4]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 30210.9 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 30210.9 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.60374 | 1 | no | NA | 30210.9 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30210.9 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21489e-07 | 2.08009e-06 | yes | NA | 41725.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336944 | 1 | no | 0.277413 | 41725.7 | Computed successfully. Mean diff=41725.7, median diff=-0.0446892. 95% bootstrap CI for mean diff: [-185.303, 125256]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 41725.7 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41725.7 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.471153 | 1 | no | NA | 41725.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41725.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.31159e-07 | 2.08009e-06 | yes | NA | 32518 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338333 | 1 | no | 0.276584 | 32518 | Computed successfully. Mean diff=32518, median diff=-0.00886047. 95% bootstrap CI for mean diff: [-333.595, 97861.6]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 32518 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 32518 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.587541 | 1 | no | NA | 32518 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32518 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 8.43077 | 0.0770137 | no | Computed successfully. |
| repeated_measures_anova | 1.00033 | 0.416669 | no | Computed successfully. |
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
