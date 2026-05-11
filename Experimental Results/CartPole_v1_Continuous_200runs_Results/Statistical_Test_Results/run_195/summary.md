# Statistical Summary: run_195.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20081e-07 | 2.08032e-06 | yes | NA | 44560.1 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336772 | 1 | no | 0.277516 | 44560.1 | Computed successfully. Mean diff=44560.1, median diff=0.378392. 95% bootstrap CI for mean diff: [-160.93, 133722]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44560.1 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44560.1 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426157 | 1 | no | NA | 44560.1 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44560.1 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.2948e-07 | 2.08032e-06 | yes | NA | 30364.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33824 | 1 | no | 0.27664 | 30364.7 | Computed successfully. Mean diff=30364.7, median diff=0.12045. 95% bootstrap CI for mean diff: [-284.416, 91358.1]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 30364.7 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 30364.7 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.605839 | 1 | no | NA | 30364.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30364.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.22576e-07 | 2.08032e-06 | yes | NA | 41694.2 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337062 | 1 | no | 0.277343 | 41694.2 | Computed successfully. Mean diff=41694.2, median diff=0.0756028. 95% bootstrap CI for mean diff: [-208.11, 125190]. |
| NASH-QL | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 41694.2 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 41694.2 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.509049 | 1 | no | NA | 41694.2 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41694.2 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.30979e-07 | 2.08032e-06 | yes | NA | 28736.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338002 | 1 | no | 0.276782 | 28736.3 | Computed successfully. Mean diff=28736.3, median diff=0.224763. 95% bootstrap CI for mean diff: [-263.197, 86434]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 28736.3 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 28736.3 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.585841 | 1 | no | NA | 28736.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28736.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.3538 | 0.00967022 | yes | Computed successfully. |
| repeated_measures_anova | 1.0005 | 0.416578 | no | Computed successfully. |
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
