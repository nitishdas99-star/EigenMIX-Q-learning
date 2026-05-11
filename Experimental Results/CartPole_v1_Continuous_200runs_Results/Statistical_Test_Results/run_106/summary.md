# Statistical Summary: run_106.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20076e-07 | 2.08031e-06 | yes | NA | 44605.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336764 | 1 | no | 0.27752 | 44605.7 | Computed successfully. Mean diff=44605.7, median diff=0.48796. 95% bootstrap CI for mean diff: [-160.529, 133857]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.216309 | 0.865234 | no | 0.406593 | 44605.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.266846 | 1 | no | 0.384615 | 44605.7 | Wins=9, losses=4, ties=0. |
| EAC-TD3 | permutation_test | 0.421858 | 1 | no | NA | 44605.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44605.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.24574e-07 | 2.08031e-06 | yes | NA | 31721.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337979 | 1 | no | 0.276795 | 31721.7 | Computed successfully. Mean diff=31721.7, median diff=0.291534. 95% bootstrap CI for mean diff: [-231.949, 95380.6]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 31721.7 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 31721.7 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.633937 | 1 | no | NA | 31721.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 31721.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21224e-07 | 2.08031e-06 | yes | NA | 41057 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336873 | 1 | no | 0.277455 | 41057 | Computed successfully. Mean diff=41057, median diff=0.09194. 95% bootstrap CI for mean diff: [-170.533, 123233]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 41057 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41057 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.462154 | 1 | no | NA | 41057 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41057 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25534e-07 | 2.08031e-06 | yes | NA | 31249 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337713 | 1 | no | 0.276954 | 31249 | Computed successfully. Mean diff=31249, median diff=0.24412. 95% bootstrap CI for mean diff: [-217.984, 93926.2]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 31249 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 31249 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.593541 | 1 | no | NA | 31249 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31249 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.176 | 0.0375651 | yes | Computed successfully. |
| repeated_measures_anova | 1.00062 | 0.416515 | no | Computed successfully. |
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
