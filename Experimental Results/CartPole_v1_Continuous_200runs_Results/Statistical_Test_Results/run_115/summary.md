# Statistical Summary: run_115.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.2017e-07 | 2.08068e-06 | yes | NA | 44359.9 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336761 | 1 | no | 0.277522 | 44359.9 | Computed successfully. Mean diff=44359.9, median diff=0.351238. 95% bootstrap CI for mean diff: [-160.268, 133119]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44359.9 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44359.9 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.423158 | 1 | no | NA | 44359.9 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44359.9 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.27028e-07 | 2.08068e-06 | yes | NA | 29420.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337894 | 1 | no | 0.276846 | 29420.1 | Computed successfully. Mean diff=29420.1, median diff=-0.048063. 95% bootstrap CI for mean diff: [-226.126, 88457.7]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 29420.1 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 29420.1 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.60344 | 1 | no | NA | 29420.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 29420.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20806e-07 | 2.08068e-06 | yes | NA | 42278.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336885 | 1 | no | 0.277448 | 42278.5 | Computed successfully. Mean diff=42278.5, median diff=0.0103752. 95% bootstrap CI for mean diff: [-170.551, 126898]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 42278.5 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 42278.5 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.463154 | 1 | no | NA | 42278.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42278.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25794e-07 | 2.08068e-06 | yes | NA | 32161.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337695 | 1 | no | 0.276965 | 32161.3 | Computed successfully. Mean diff=32161.3, median diff=-0.00633134. 95% bootstrap CI for mean diff: [-220.166, 96665]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 32161.3 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 32161.3 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.60404 | 1 | no | NA | 32161.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32161.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.176 | 0.0375651 | yes | Computed successfully. |
| repeated_measures_anova | 1.00078 | 0.416435 | no | Computed successfully. |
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
