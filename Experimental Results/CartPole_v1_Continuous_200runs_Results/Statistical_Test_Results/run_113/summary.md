# Statistical Summary: run_113.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20041e-07 | 2.08017e-06 | yes | NA | 44703.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336765 | 1 | no | 0.27752 | 44703.3 | Computed successfully. Mean diff=44703.3, median diff=0.638328. 95% bootstrap CI for mean diff: [-160.26, 134150]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44703.3 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44703.3 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422758 | 1 | no | NA | 44703.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44703.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.27906e-07 | 2.08017e-06 | yes | NA | 28303.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337916 | 1 | no | 0.276833 | 28303.6 | Computed successfully. Mean diff=28303.6, median diff=0.0999901. 95% bootstrap CI for mean diff: [-224.172, 85105.5]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 28303.6 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 28303.6 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.60394 | 1 | no | NA | 28303.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 28303.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20882e-07 | 2.08017e-06 | yes | NA | 42080.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336862 | 1 | no | 0.277462 | 42080.5 | Computed successfully. Mean diff=42080.5, median diff=0.200791. 95% bootstrap CI for mean diff: [-170.018, 126300]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 42080.5 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 42080.5 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.461354 | 1 | no | NA | 42080.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42080.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.2894e-07 | 2.08017e-06 | yes | NA | 28042 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337755 | 1 | no | 0.276929 | 28042 | Computed successfully. Mean diff=28042, median diff=0.320374. 95% bootstrap CI for mean diff: [-219.191, 84302.8]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 28042 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 28042 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.59864 | 1 | no | NA | 28042 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28042 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.048 | 0.0396268 | yes | Computed successfully. |
| repeated_measures_anova | 1.00112 | 0.416255 | no | Computed successfully. |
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
