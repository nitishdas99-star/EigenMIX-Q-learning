# Statistical Summary: run_051.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20256e-07 | 2.08102e-06 | yes | NA | 44229.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336747 | 1 | no | 0.27753 | 44229.3 | Computed successfully. Mean diff=44229.3, median diff=0.393076. 95% bootstrap CI for mean diff: [-159.143, 132726]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 0.975586 | no | 0.362637 | 44229.3 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44229.3 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422458 | 1 | no | NA | 44229.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44229.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.2778e-07 | 2.08102e-06 | yes | NA | 29095.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337848 | 1 | no | 0.276874 | 29095.1 | Computed successfully. Mean diff=29095.1, median diff=0.119905. 95% bootstrap CI for mean diff: [-224.133, 87477]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 29095.1 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 29095.1 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.60334 | 1 | no | NA | 29095.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 29095.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20885e-07 | 2.08102e-06 | yes | NA | 42226 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336853 | 1 | no | 0.277467 | 42226 | Computed successfully. Mean diff=42226, median diff=0.134965. 95% bootstrap CI for mean diff: [-168.06, 126735]. |
| NASH-QL | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 42226 | Computed successfully. |
| NASH-QL | sign_test | 0.266846 | 1 | no | 0.384615 | 42226 | Wins=9, losses=4, ties=0. |
| NASH-QL | permutation_test | 0.448855 | 1 | no | NA | 42226 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42226 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.2795e-07 | 2.08102e-06 | yes | NA | 29464.5 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337636 | 1 | no | 0.277 | 29464.5 | Computed successfully. Mean diff=29464.5, median diff=0.0370039. 95% bootstrap CI for mean diff: [-213.66, 88560.8]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 29464.5 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 29464.5 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.587141 | 1 | no | NA | 29464.5 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 29464.5 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.232 | 0.0240767 | yes | Computed successfully. |
| repeated_measures_anova | 1.00104 | 0.416298 | no | Computed successfully. |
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
