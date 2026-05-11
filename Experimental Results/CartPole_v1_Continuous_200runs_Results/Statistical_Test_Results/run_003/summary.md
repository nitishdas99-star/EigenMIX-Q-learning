# Statistical Summary: run_003.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20037e-07 | 2.08015e-06 | yes | NA | 44667.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336776 | 1 | no | 0.277513 | 44667.5 | Computed successfully. Mean diff=44667.5, median diff=0.281339. 95% bootstrap CI for mean diff: [-161.605, 134044]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44667.5 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44667.5 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426757 | 1 | no | NA | 44667.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44667.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.25726e-07 | 2.08015e-06 | yes | NA | 30268.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33789 | 1 | no | 0.276848 | 30268.2 | Computed successfully. Mean diff=30268.2, median diff=0.160321. 95% bootstrap CI for mean diff: [-224.177, 91001.9]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 30268.2 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 30268.2 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.610439 | 1 | no | NA | 30268.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30268.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21139e-07 | 2.08015e-06 | yes | NA | 41042.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336899 | 1 | no | 0.27744 | 41042.6 | Computed successfully. Mean diff=41042.6, median diff=0.0300357. 95% bootstrap CI for mean diff: [-172.024, 123195]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 41042.6 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41042.6 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.469253 | 1 | no | NA | 41042.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41042.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.28358e-07 | 2.08015e-06 | yes | NA | 28277.5 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337792 | 1 | no | 0.276907 | 28277.5 | Computed successfully. Mean diff=28277.5, median diff=-0.0644145. 95% bootstrap CI for mean diff: [-219.466, 85013.5]. |
| HetUp-QL | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 28277.5 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 28277.5 | Wins=5, losses=8, ties=0. |
| HetUp-QL | permutation_test | 0.60464 | 1 | no | NA | 28277.5 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28277.5 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.304 | 0.0356067 | yes | Computed successfully. |
| repeated_measures_anova | 1.00085 | 0.416399 | no | Computed successfully. |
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
