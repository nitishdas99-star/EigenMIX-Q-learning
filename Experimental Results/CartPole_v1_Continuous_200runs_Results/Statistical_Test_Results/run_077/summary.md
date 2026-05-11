# Statistical Summary: run_077.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20167e-07 | 2.08067e-06 | yes | NA | 44496.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336748 | 1 | no | 0.27753 | 44496.4 | Computed successfully. Mean diff=44496.4, median diff=0.470831. 95% bootstrap CI for mean diff: [-158.989, 133527]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.216309 | 0.865234 | no | 0.406593 | 44496.4 | Computed successfully. |
| EAC-TD3 | sign_test | 0.266846 | 1 | no | 0.384615 | 44496.4 | Wins=9, losses=4, ties=0. |
| EAC-TD3 | permutation_test | 0.423658 | 1 | no | NA | 44496.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44496.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.32059e-07 | 2.08067e-06 | yes | NA | 24853.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338019 | 1 | no | 0.276772 | 24853.2 | Computed successfully. Mean diff=24853.2, median diff=0.189687. 95% bootstrap CI for mean diff: [-225.752, 74755.1]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 24853.2 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 24853.2 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.605339 | 1 | no | NA | 24853.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 24853.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21043e-07 | 2.08067e-06 | yes | NA | 41800.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336846 | 1 | no | 0.277472 | 41800.1 | Computed successfully. Mean diff=41800.1, median diff=0.101073. 95% bootstrap CI for mean diff: [-168.055, 125457]. |
| NASH-QL | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 41800.1 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 41800.1 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.444656 | 1 | no | NA | 41800.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41800.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27323e-07 | 2.08067e-06 | yes | NA | 30442.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337634 | 1 | no | 0.277001 | 30442.2 | Computed successfully. Mean diff=30442.2, median diff=0.241612. 95% bootstrap CI for mean diff: [-215.08, 91497.4]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 30442.2 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 30442.2 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.593241 | 1 | no | NA | 30442.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 30442.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.888 | 0.00766123 | yes | Computed successfully. |
| repeated_measures_anova | 1.00128 | 0.416172 | no | Computed successfully. |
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
