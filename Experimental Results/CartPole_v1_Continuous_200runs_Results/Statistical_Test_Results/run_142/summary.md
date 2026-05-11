# Statistical Summary: run_142.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20149e-07 | 2.0806e-06 | yes | NA | 44516.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336751 | 1 | no | 0.277528 | 44516.7 | Computed successfully. Mean diff=44516.7, median diff=0.546979. 95% bootstrap CI for mean diff: [-159.302, 133588]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44516.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44516.7 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422158 | 1 | no | NA | 44516.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44516.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.27979e-07 | 2.0806e-06 | yes | NA | 30106.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337905 | 1 | no | 0.276839 | 30106.5 | Computed successfully. Mean diff=30106.5, median diff=0.168046. 95% bootstrap CI for mean diff: [-244.849, 90530.7]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 30106.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 30106.5 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.578542 | 1 | no | NA | 30106.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30106.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.2179e-07 | 2.0806e-06 | yes | NA | 41805.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336948 | 1 | no | 0.277411 | 41805.1 | Computed successfully. Mean diff=41805.1, median diff=-0.0660333. 95% bootstrap CI for mean diff: [-188.373, 125497]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 41805.1 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41805.1 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.471053 | 1 | no | NA | 41805.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41805.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27264e-07 | 2.0806e-06 | yes | NA | 33257.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337825 | 1 | no | 0.276887 | 33257.9 | Computed successfully. Mean diff=33257.9, median diff=0.0897021. 95% bootstrap CI for mean diff: [-260.406, 99992.8]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 33257.9 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 33257.9 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.578542 | 1 | no | NA | 33257.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 33257.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 14.4615 | 0.00595878 | yes | Computed successfully. |
| repeated_measures_anova | 1.00052 | 0.416569 | no | Computed successfully. |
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
