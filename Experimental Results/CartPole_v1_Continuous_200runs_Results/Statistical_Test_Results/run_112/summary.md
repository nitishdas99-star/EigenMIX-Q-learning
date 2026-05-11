# Statistical Summary: run_112.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20115e-07 | 2.08046e-06 | yes | NA | 44477.9 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336769 | 1 | no | 0.277518 | 44477.9 | Computed successfully. Mean diff=44477.9, median diff=0.620182. 95% bootstrap CI for mean diff: [-160.683, 133475]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.216309 | 0.865234 | no | 0.406593 | 44477.9 | Computed successfully. |
| EAC-TD3 | sign_test | 0.266846 | 1 | no | 0.384615 | 44477.9 | Wins=9, losses=4, ties=0. |
| EAC-TD3 | permutation_test | 0.425957 | 1 | no | NA | 44477.9 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44477.9 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.26413e-07 | 2.08046e-06 | yes | NA | 30285.8 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337776 | 1 | no | 0.276916 | 30285.8 | Computed successfully. Mean diff=30285.8, median diff=0.189324. 95% bootstrap CI for mean diff: [-219.609, 91042.7]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 30285.8 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 30285.8 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.59974 | 1 | no | NA | 30285.8 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30285.8 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21003e-07 | 2.08046e-06 | yes | NA | 41754.9 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33687 | 1 | no | 0.277457 | 41754.9 | Computed successfully. Mean diff=41754.9, median diff=-0.0190727. 95% bootstrap CI for mean diff: [-170.532, 125325]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 41754.9 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41754.9 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.463454 | 1 | no | NA | 41754.9 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41754.9 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.28582e-07 | 2.08046e-06 | yes | NA | 27978.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337659 | 1 | no | 0.276986 | 27978.1 | Computed successfully. Mean diff=27978.1, median diff=-0.0521575. 95% bootstrap CI for mean diff: [-211.129, 84099.1]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 27978.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 27978.1 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.586841 | 1 | no | NA | 27978.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 27978.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.312 | 0.00984777 | yes | Computed successfully. |
| repeated_measures_anova | 1.00095 | 0.416345 | no | Computed successfully. |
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
