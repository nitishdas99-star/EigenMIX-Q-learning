# Statistical Summary: run_187.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.1601e-07 | 2.06404e-06 | yes | NA | 67838.9 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337495 | 1 | no | 0.277084 | 67838.9 | Computed successfully. Mean diff=67838.9, median diff=0.547069. 95% bootstrap CI for mean diff: [-320.302, 203770]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67838.9 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67838.9 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.521448 | 1 | no | NA | 67838.9 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67838.9 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17868e-07 | 2.06404e-06 | yes | NA | 54718.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33837 | 1 | no | 0.276563 | 54718.5 | Computed successfully. Mean diff=54718.5, median diff=-0.0832188. 95% bootstrap CI for mean diff: [-396.833, 164587]. |
| TPN | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 54718.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 54718.5 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.794321 | 1 | no | NA | 54718.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54718.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16221e-07 | 2.06404e-06 | yes | NA | 65714.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337609 | 1 | no | 0.277016 | 65714.1 | Computed successfully. Mean diff=65714.1, median diff=0.0283122. 95% bootstrap CI for mean diff: [-332.827, 197424]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 65714.1 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 65714.1 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.533747 | 1 | no | NA | 65714.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65714.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17501e-07 | 2.06404e-06 | yes | NA | 56415.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338203 | 1 | no | 0.276662 | 56415.3 | Computed successfully. Mean diff=56415.3, median diff=0.1618. 95% bootstrap CI for mean diff: [-386.42, 169648]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 56415.3 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 56415.3 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.69733 | 1 | no | NA | 56415.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56415.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 7.56923 | 0.108695 | no | Computed successfully. |
| repeated_measures_anova | 0.997113 | 0.418342 | no | Computed successfully. |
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
