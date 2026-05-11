# Statistical Summary: run_083.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20262e-07 | 2.08105e-06 | yes | NA | 44283.2 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336739 | 1 | no | 0.277535 | 44283.2 | Computed successfully. Mean diff=44283.2, median diff=0.454548. 95% bootstrap CI for mean diff: [-158.011, 132886]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.216309 | 0.865234 | no | 0.406593 | 44283.2 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44283.2 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.421558 | 1 | no | NA | 44283.2 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44283.2 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.31346e-07 | 2.08105e-06 | yes | NA | 24955.8 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337876 | 1 | no | 0.276857 | 24955.8 | Computed successfully. Mean diff=24955.8, median diff=-0.0444288. 95% bootstrap CI for mean diff: [-216.382, 75048]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 24955.8 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 24955.8 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.594241 | 1 | no | NA | 24955.8 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 24955.8 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21057e-07 | 2.08105e-06 | yes | NA | 41751.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336834 | 1 | no | 0.277479 | 41751.7 | Computed successfully. Mean diff=41751.7, median diff=0.0796984. 95% bootstrap CI for mean diff: [-167.102, 125310]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 41751.7 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41751.7 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.445355 | 1 | no | NA | 41751.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41751.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.26522e-07 | 2.08105e-06 | yes | NA | 30944.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33753 | 1 | no | 0.277063 | 30944.7 | Computed successfully. Mean diff=30944.7, median diff=-0.00947201. 95% bootstrap CI for mean diff: [-208.176, 92989.6]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 30944.7 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 30944.7 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.578242 | 1 | no | NA | 30944.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 30944.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 14.144 | 0.00684937 | yes | Computed successfully. |
| repeated_measures_anova | 1.00127 | 0.416179 | no | Computed successfully. |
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
