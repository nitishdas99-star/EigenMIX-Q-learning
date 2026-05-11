# Statistical Summary: run_121.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.2013e-07 | 2.08052e-06 | yes | NA | 44428.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336771 | 1 | no | 0.277516 | 44428.7 | Computed successfully. Mean diff=44428.7, median diff=0.348697. 95% bootstrap CI for mean diff: [-161.24, 133328]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44428.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44428.7 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422158 | 1 | no | NA | 44428.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44428.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28223e-07 | 2.08052e-06 | yes | NA | 31368.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338111 | 1 | no | 0.276717 | 31368.3 | Computed successfully. Mean diff=31368.3, median diff=0.0479932. 95% bootstrap CI for mean diff: [-271.681, 94352.7]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 31368.3 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 31368.3 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.609839 | 1 | no | NA | 31368.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 31368.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.23421e-07 | 2.08052e-06 | yes | NA | 41827.2 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33717 | 1 | no | 0.277278 | 41827.2 | Computed successfully. Mean diff=41827.2, median diff=0.111325. 95% bootstrap CI for mean diff: [-228.921, 125615]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 41827.2 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41827.2 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.531847 | 1 | no | NA | 41827.2 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41827.2 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.3071e-07 | 2.08052e-06 | yes | NA | 29219.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338027 | 1 | no | 0.276767 | 29219.2 | Computed successfully. Mean diff=29219.2, median diff=-0.0301754. 95% bootstrap CI for mean diff: [-262.987, 87885.4]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 29219.2 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 29219.2 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.594241 | 1 | no | NA | 29219.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 29219.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.2615 | 0.0237767 | yes | Computed successfully. |
| repeated_measures_anova | 1.0002 | 0.416733 | no | Computed successfully. |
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
