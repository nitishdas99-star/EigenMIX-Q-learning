# Statistical Summary: run_126.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16062e-07 | 2.06425e-06 | yes | NA | 67598.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337497 | 1 | no | 0.277083 | 67598.3 | Computed successfully. Mean diff=67598.3, median diff=0.410967. 95% bootstrap CI for mean diff: [-320.233, 203049]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67598.3 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67598.3 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.526247 | 1 | no | NA | 67598.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67598.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19247e-07 | 2.06425e-06 | yes | NA | 50221 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338433 | 1 | no | 0.276525 | 50221 | Computed successfully. Mean diff=50221, median diff=-0.106354. 95% bootstrap CI for mean diff: [-389.74, 151081]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | -0.120879 | 50221 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 50221 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.763224 | 1 | no | NA | 50221 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 50221 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16476e-07 | 2.06425e-06 | yes | NA | 64365.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337614 | 1 | no | 0.277013 | 64365.1 | Computed successfully. Mean diff=64365.1, median diff=-0.0559433. 95% bootstrap CI for mean diff: [-331.983, 193375]. |
| NASH-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 64365.1 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 64365.1 | Wins=5, losses=8, ties=0. |
| NASH-QL | permutation_test | 0.534747 | 1 | no | NA | 64365.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64365.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19288e-07 | 2.06425e-06 | yes | NA | 50512.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33834 | 1 | no | 0.27658 | 50512.3 | Computed successfully. Mean diff=50512.3, median diff=-0.0689254. 95% bootstrap CI for mean diff: [-384.293, 151940]. |
| HetUp-QL | wilcoxon_signed_rank | 1 | 1 | no | 0.010989 | 50512.3 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 50512.3 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.716528 | 1 | no | NA | 50512.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50512.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.5077 | 0.0214135 | yes | Computed successfully. |
| repeated_measures_anova | 0.997376 | 0.418205 | no | Computed successfully. |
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
