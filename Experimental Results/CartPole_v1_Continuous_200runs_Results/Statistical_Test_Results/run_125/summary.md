# Statistical Summary: run_125.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20154e-07 | 2.08062e-06 | yes | NA | 44377 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.33677 | 1 | no | 0.277517 | 44377 | Computed successfully. Mean diff=44377, median diff=0.317287. 95% bootstrap CI for mean diff: [-161.261, 133172]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44377 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44377 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422958 | 1 | no | NA | 44377 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44377 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.30758e-07 | 2.08062e-06 | yes | NA | 25101.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337969 | 1 | no | 0.276802 | 25101.2 | Computed successfully. Mean diff=25101.2, median diff=-0.0472942. 95% bootstrap CI for mean diff: [-219.668, 75490.9]. |
| TPN | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 25101.2 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 25101.2 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.60464 | 1 | no | NA | 25101.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 25101.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20636e-07 | 2.08062e-06 | yes | NA | 42639.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33689 | 1 | no | 0.277445 | 42639.5 | Computed successfully. Mean diff=42639.5, median diff=0.0192019. 95% bootstrap CI for mean diff: [-171.601, 127982]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 42639.5 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 42639.5 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.461454 | 1 | no | NA | 42639.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42639.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.28122e-07 | 2.08062e-06 | yes | NA | 28616 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337599 | 1 | no | 0.277022 | 28616 | Computed successfully. Mean diff=28616, median diff=0.0366134. 95% bootstrap CI for mean diff: [-208.925, 86006.6]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 28616 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 28616 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.577742 | 1 | no | NA | 28616 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28616 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.376 | 0.00957749 | yes | Computed successfully. |
| repeated_measures_anova | 1.00122 | 0.416205 | no | Computed successfully. |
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
