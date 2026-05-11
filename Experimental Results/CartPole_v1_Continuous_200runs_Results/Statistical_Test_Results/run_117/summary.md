# Statistical Summary: run_117.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20018e-07 | 2.08007e-06 | yes | NA | 44724.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336776 | 1 | no | 0.277513 | 44724.5 | Computed successfully. Mean diff=44724.5, median diff=0.536698. 95% bootstrap CI for mean diff: [-161.473, 134216]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44724.5 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44724.5 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.426957 | 1 | no | NA | 44724.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44724.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.25293e-07 | 2.08007e-06 | yes | NA | 30909.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337988 | 1 | no | 0.27679 | 30909.7 | Computed successfully. Mean diff=30909.7, median diff=0.0768123. 95% bootstrap CI for mean diff: [-233.011, 92943.5]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 30909.7 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 30909.7 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.621138 | 1 | no | NA | 30909.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30909.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.2088e-07 | 2.08007e-06 | yes | NA | 41711.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33691 | 1 | no | 0.277433 | 41711.3 | Computed successfully. Mean diff=41711.3, median diff=0.00369425. 95% bootstrap CI for mean diff: [-172.806, 125202]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 41711.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41711.3 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.469553 | 1 | no | NA | 41711.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41711.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25638e-07 | 2.08007e-06 | yes | NA | 31169.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337828 | 1 | no | 0.276885 | 31169.2 | Computed successfully. Mean diff=31169.2, median diff=0.0362831. 95% bootstrap CI for mean diff: [-224.73, 93702.2]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 31169.2 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 31169.2 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.60284 | 1 | no | NA | 31169.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31169.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 8.768 | 0.0671673 | no | Computed successfully. |
| repeated_measures_anova | 1.00062 | 0.416517 | no | Computed successfully. |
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
