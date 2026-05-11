# Statistical Summary: run_047.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20134e-07 | 2.08054e-06 | yes | NA | 44497.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336762 | 1 | no | 0.277522 | 44497.7 | Computed successfully. Mean diff=44497.7, median diff=0.407346. 95% bootstrap CI for mean diff: [-160.091, 133533]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 44497.7 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44497.7 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.429157 | 1 | no | NA | 44497.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44497.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.31367e-07 | 2.08054e-06 | yes | NA | 24685.4 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337868 | 1 | no | 0.276862 | 24685.4 | Computed successfully. Mean diff=24685.4, median diff=0.0358404. 95% bootstrap CI for mean diff: [-215.57, 74233.5]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 24685.4 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 24685.4 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.585741 | 1 | no | NA | 24685.4 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 24685.4 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20828e-07 | 2.08054e-06 | yes | NA | 42290.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336863 | 1 | no | 0.277461 | 42290.1 | Computed successfully. Mean diff=42290.1, median diff=0.0437529. 95% bootstrap CI for mean diff: [-169.597, 126929]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 42290.1 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 42290.1 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.461354 | 1 | no | NA | 42290.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42290.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.29094e-07 | 2.08054e-06 | yes | NA | 28165.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337689 | 1 | no | 0.276968 | 28165.4 | Computed successfully. Mean diff=28165.4, median diff=0.0558465. 95% bootstrap CI for mean diff: [-215.016, 84666.1]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 28165.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 28165.4 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.590041 | 1 | no | NA | 28165.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28165.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.208 | 0.037066 | yes | Computed successfully. |
| repeated_measures_anova | 1.0013 | 0.416161 | no | Computed successfully. |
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
