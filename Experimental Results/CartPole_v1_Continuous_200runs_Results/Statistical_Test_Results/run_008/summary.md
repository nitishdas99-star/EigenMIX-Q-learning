# Statistical Summary: run_008.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20151e-07 | 2.0806e-06 | yes | NA | 44379.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336772 | 1 | no | 0.277516 | 44379.4 | Computed successfully. Mean diff=44379.4, median diff=0.602657. 95% bootstrap CI for mean diff: [-161.271, 133180]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44379.4 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44379.4 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.426057 | 1 | no | NA | 44379.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44379.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.2666e-07 | 2.0806e-06 | yes | NA | 30235.8 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33782 | 1 | no | 0.27689 | 30235.8 | Computed successfully. Mean diff=30235.8, median diff=-0.0359025. 95% bootstrap CI for mean diff: [-224.093, 90898]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 30235.8 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 30235.8 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.610839 | 1 | no | NA | 30235.8 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30235.8 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20827e-07 | 2.0806e-06 | yes | NA | 42171.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336872 | 1 | no | 0.277456 | 42171.1 | Computed successfully. Mean diff=42171.1, median diff=-0.00863065. 95% bootstrap CI for mean diff: [-170.401, 126574]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 42171.1 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 42171.1 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.463454 | 1 | no | NA | 42171.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42171.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25299e-07 | 2.0806e-06 | yes | NA | 32707.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337565 | 1 | no | 0.277042 | 32707.3 | Computed successfully. Mean diff=32707.3, median diff=0.10515. 95% bootstrap CI for mean diff: [-211.851, 98287.2]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 32707.3 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 32707.3 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.585841 | 1 | no | NA | 32707.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32707.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 8.768 | 0.0671673 | no | Computed successfully. |
| repeated_measures_anova | 1.00073 | 0.41646 | no | Computed successfully. |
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
