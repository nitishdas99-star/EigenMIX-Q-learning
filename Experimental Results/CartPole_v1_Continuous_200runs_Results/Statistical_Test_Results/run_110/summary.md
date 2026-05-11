# Statistical Summary: run_110.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20184e-07 | 2.08074e-06 | yes | NA | 44357.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336764 | 1 | no | 0.27752 | 44357.8 | Computed successfully. Mean diff=44357.8, median diff=0.385057. 95% bootstrap CI for mean diff: [-160.636, 133114]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44357.8 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44357.8 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.426957 | 1 | no | NA | 44357.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44357.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.29035e-07 | 2.08074e-06 | yes | NA | 27588.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337902 | 1 | no | 0.276841 | 27588.1 | Computed successfully. Mean diff=27588.1, median diff=0.0452804. 95% bootstrap CI for mean diff: [-225.176, 82957.7]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 27588.1 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 27588.1 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.60134 | 1 | no | NA | 27588.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27588.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20779e-07 | 2.08074e-06 | yes | NA | 42297.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336858 | 1 | no | 0.277464 | 42297.6 | Computed successfully. Mean diff=42297.6, median diff=0.0616834. 95% bootstrap CI for mean diff: [-169.467, 126951]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 42297.6 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 42297.6 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.461554 | 1 | no | NA | 42297.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42297.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27464e-07 | 2.08074e-06 | yes | NA | 30398 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337708 | 1 | no | 0.276957 | 30398 | Computed successfully. Mean diff=30398, median diff=0.0850003. 95% bootstrap CI for mean diff: [-218.738, 91372.2]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 30398 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 30398 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.593241 | 1 | no | NA | 30398 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 30398 | Bootstrap CI based on 10000 samples and seed=42. |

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
