# Statistical Summary: run_080.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16041e-07 | 2.059e-06 | yes | NA | 67703.1 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337494 | 1 | no | 0.277085 | 67703.1 | Computed successfully. Mean diff=67703.1, median diff=0.385038. 95% bootstrap CI for mean diff: [-320.281, 203362]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 67703.1 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67703.1 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.516948 | 1 | no | NA | 67703.1 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67703.1 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17829e-07 | 2.059e-06 | yes | NA | 49605.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338211 | 1 | no | 0.276657 | 49605.6 | Computed successfully. Mean diff=49605.6, median diff=-0.0191806. 95% bootstrap CI for mean diff: [-336.36, 149172]. |
| TPN | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 49605.6 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 49605.6 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.716828 | 1 | no | NA | 49605.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 49605.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.14749e-07 | 2.059e-06 | yes | NA | 64855.2 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337396 | 1 | no | 0.277143 | 64855.2 | Computed successfully. Mean diff=64855.2, median diff=0.101685. 95% bootstrap CI for mean diff: [-252.069, 194765]. |
| NASH-QL | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 64855.2 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 64855.2 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.531747 | 1 | no | NA | 64855.2 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64855.2 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17412e-07 | 2.059e-06 | yes | NA | 52873.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338121 | 1 | no | 0.276711 | 52873.9 | Computed successfully. Mean diff=52873.9, median diff=-0.0221557. 95% bootstrap CI for mean diff: [-331.759, 158973]. |
| HetUp-QL | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 52873.9 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 52873.9 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.711029 | 1 | no | NA | 52873.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 52873.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.0462 | 0.0110525 | yes | Computed successfully. |
| repeated_measures_anova | 0.997834 | 0.417966 | no | Computed successfully. |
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
