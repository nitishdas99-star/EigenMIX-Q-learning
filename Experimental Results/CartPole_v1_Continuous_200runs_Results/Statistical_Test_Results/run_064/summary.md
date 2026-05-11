# Statistical Summary: run_064.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20101e-07 | 2.08041e-06 | yes | NA | 44481.2 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336772 | 1 | no | 0.277516 | 44481.2 | Computed successfully. Mean diff=44481.2, median diff=0.168098. 95% bootstrap CI for mean diff: [-161.018, 133485]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44481.2 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44481.2 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.423358 | 1 | no | NA | 44481.2 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44481.2 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.26122e-07 | 2.08041e-06 | yes | NA | 30351.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337762 | 1 | no | 0.276924 | 30351.5 | Computed successfully. Mean diff=30351.5, median diff=0.0236362. 95% bootstrap CI for mean diff: [-217.697, 91236.4]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 30351.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 30351.5 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.60314 | 1 | no | NA | 30351.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30351.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21116e-07 | 2.08041e-06 | yes | NA | 41474.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336888 | 1 | no | 0.277446 | 41474.1 | Computed successfully. Mean diff=41474.1, median diff=0.103207. 95% bootstrap CI for mean diff: [-171.396, 124487]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 41474.1 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41474.1 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.462154 | 1 | no | NA | 41474.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41474.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25951e-07 | 2.08041e-06 | yes | NA | 31754.6 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337699 | 1 | no | 0.276962 | 31754.6 | Computed successfully. Mean diff=31754.6, median diff=0.04189. 95% bootstrap CI for mean diff: [-220.335, 95444.5]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 31754.6 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 31754.6 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.60064 | 1 | no | NA | 31754.6 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31754.6 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.488 | 0.0215938 | yes | Computed successfully. |
| repeated_measures_anova | 1.0007 | 0.416477 | no | Computed successfully. |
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
