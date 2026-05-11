# Statistical Summary: run_006.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20082e-07 | 2.08033e-06 | yes | NA | 44669.9 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336755 | 1 | no | 0.277525 | 44669.9 | Computed successfully. Mean diff=44669.9, median diff=0.460979. 95% bootstrap CI for mean diff: [-159.619, 134048]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44669.9 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44669.9 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.422858 | 1 | no | NA | 44669.9 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44669.9 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.25774e-07 | 2.08033e-06 | yes | NA | 30568.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337844 | 1 | no | 0.276876 | 30568.2 | Computed successfully. Mean diff=30568.2, median diff=0.141793. 95% bootstrap CI for mean diff: [-223.671, 91900.1]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 30568.2 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 30568.2 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.607839 | 1 | no | NA | 30568.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30568.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20601e-07 | 2.08033e-06 | yes | NA | 42742 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336856 | 1 | no | 0.277465 | 42742 | Computed successfully. Mean diff=42742, median diff=0.0128868. 95% bootstrap CI for mean diff: [-168.687, 128283]. |
| NASH-QL | wilcoxon_signed_rank | 0.541748 | 1 | no | 0.208791 | 42742 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 42742 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.446155 | 1 | no | NA | 42742 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42742 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.26303e-07 | 2.08033e-06 | yes | NA | 31244.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337661 | 1 | no | 0.276985 | 31244.9 | Computed successfully. Mean diff=31244.9, median diff=0.0165875. 95% bootstrap CI for mean diff: [-215.913, 93910.1]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 31244.9 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 31244.9 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.593641 | 1 | no | NA | 31244.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31244.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 7.648 | 0.105357 | no | Computed successfully. |
| repeated_measures_anova | 1.00086 | 0.416392 | no | Computed successfully. |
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
