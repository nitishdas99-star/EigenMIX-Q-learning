# Statistical Summary: run_114.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16041e-07 | 2.06416e-06 | yes | NA | 67809.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337488 | 1 | no | 0.277088 | 67809.7 | Computed successfully. Mean diff=67809.7, median diff=0.519123. 95% bootstrap CI for mean diff: [-318.78, 203681]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 67809.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.266846 | 1 | no | 0.384615 | 67809.7 | Wins=9, losses=4, ties=0. |
| EAC-TD3 | permutation_test | 0.527647 | 1 | no | NA | 67809.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67809.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19523e-07 | 2.06416e-06 | yes | NA | 48455.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338627 | 1 | no | 0.27641 | 48455.2 | Computed successfully. Mean diff=48455.2, median diff=-1.56389. 95% bootstrap CI for mean diff: [-404.454, 145815]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 48455.2 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 48455.2 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.845315 | 1 | no | NA | 48455.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 48455.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16443e-07 | 2.06416e-06 | yes | NA | 64684.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337605 | 1 | no | 0.277018 | 64684.4 | Computed successfully. Mean diff=64684.4, median diff=0.1113. 95% bootstrap CI for mean diff: [-330.755, 194332]. |
| NASH-QL | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 64684.4 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 64684.4 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.531747 | 1 | no | NA | 64684.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64684.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1875e-07 | 2.06416e-06 | yes | NA | 52258.8 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338364 | 1 | no | 0.276566 | 52258.8 | Computed successfully. Mean diff=52258.8, median diff=0.0499719. 95% bootstrap CI for mean diff: [-391.652, 157195]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 52258.8 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 52258.8 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.744126 | 1 | no | NA | 52258.8 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 52258.8 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.76 | 0.00810178 | yes | Computed successfully. |
| repeated_measures_anova | 0.997395 | 0.418195 | no | Computed successfully. |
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
