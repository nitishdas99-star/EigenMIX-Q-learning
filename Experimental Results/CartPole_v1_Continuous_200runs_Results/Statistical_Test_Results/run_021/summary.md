# Statistical Summary: run_021.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20143e-07 | 2.08057e-06 | yes | NA | 44624.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336739 | 1 | no | 0.277535 | 44624.5 | Computed successfully. Mean diff=44624.5, median diff=0.523308. 95% bootstrap CI for mean diff: [-157.915, 133909]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44624.5 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44624.5 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422458 | 1 | no | NA | 44624.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44624.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.26416e-07 | 2.08057e-06 | yes | NA | 30720.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33782 | 1 | no | 0.27689 | 30720.5 | Computed successfully. Mean diff=30720.5, median diff=0.0493599. 95% bootstrap CI for mean diff: [-226.754, 92354.7]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 30720.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 30720.5 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.60284 | 1 | no | NA | 30720.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30720.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20841e-07 | 2.08057e-06 | yes | NA | 42277.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336843 | 1 | no | 0.277473 | 42277.5 | Computed successfully. Mean diff=42277.5, median diff=-0.0151367. 95% bootstrap CI for mean diff: [-167.673, 126889]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 42277.5 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 42277.5 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.447355 | 1 | no | NA | 42277.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42277.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25342e-07 | 2.08057e-06 | yes | NA | 33146.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337624 | 1 | no | 0.277007 | 33146.4 | Computed successfully. Mean diff=33146.4, median diff=-0.0288549. 95% bootstrap CI for mean diff: [-217.451, 99615.5]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 33146.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 33146.4 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.59864 | 1 | no | NA | 33146.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 33146.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.456 | 0.0218901 | yes | Computed successfully. |
| repeated_measures_anova | 1.00079 | 0.416428 | no | Computed successfully. |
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
