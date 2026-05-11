# Statistical Summary: run_038.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16085e-07 | 2.06434e-06 | yes | NA | 67406.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337498 | 1 | no | 0.277082 | 67406.3 | Computed successfully. Mean diff=67406.3, median diff=0.271641. 95% bootstrap CI for mean diff: [-319.843, 202472]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67406.3 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67406.3 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.528547 | 1 | no | NA | 67406.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67406.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18535e-07 | 2.06434e-06 | yes | NA | 51013.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338518 | 1 | no | 0.276474 | 51013.7 | Computed successfully. Mean diff=51013.7, median diff=-1.568. 95% bootstrap CI for mean diff: [-404.506, 153482]. |
| TPN | wilcoxon_signed_rank | 0.375732 | 1 | no | -0.296703 | 51013.7 | Computed successfully. |
| TPN | sign_test | 0.266846 | 1 | no | -0.384615 | 51013.7 | Wins=4, losses=9, ties=0. |
| TPN | permutation_test | 0.819918 | 1 | no | NA | 51013.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 51013.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16404e-07 | 2.06434e-06 | yes | NA | 64718.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337614 | 1 | no | 0.277013 | 64718.3 | Computed successfully. Mean diff=64718.3, median diff=-0.00205112. 95% bootstrap CI for mean diff: [-332.337, 194436]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 64718.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 64718.3 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534347 | 1 | no | NA | 64718.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64718.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17718e-07 | 2.06434e-06 | yes | NA | 54970.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338243 | 1 | no | 0.276638 | 54970.7 | Computed successfully. Mean diff=54970.7, median diff=-0.127453. 95% bootstrap CI for mean diff: [-388.403, 165316]. |
| HetUp-QL | wilcoxon_signed_rank | 1 | 1 | no | -0.010989 | 54970.7 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 54970.7 | Wins=5, losses=8, ties=0. |
| HetUp-QL | permutation_test | 0.69593 | 1 | no | NA | 54970.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 54970.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 14.848 | 0.00502708 | yes | Computed successfully. |
| repeated_measures_anova | 0.997201 | 0.418296 | no | Computed successfully. |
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
