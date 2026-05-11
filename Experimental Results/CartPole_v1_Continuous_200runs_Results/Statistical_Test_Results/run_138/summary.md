# Statistical Summary: run_138.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20111e-07 | 2.08044e-06 | yes | NA | 44595.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336753 | 1 | no | 0.277527 | 44595.6 | Computed successfully. Mean diff=44595.6, median diff=0.278121. 95% bootstrap CI for mean diff: [-159.4, 133825]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44595.6 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44595.6 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422058 | 1 | no | NA | 44595.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44595.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.25779e-07 | 2.08044e-06 | yes | NA | 30934.8 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337973 | 1 | no | 0.276799 | 30934.8 | Computed successfully. Mean diff=30934.8, median diff=-0.0301558. 95% bootstrap CI for mean diff: [-232.534, 93018]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 30934.8 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 30934.8 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.636536 | 1 | no | NA | 30934.8 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30934.8 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20638e-07 | 2.08044e-06 | yes | NA | 42584.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336881 | 1 | no | 0.277451 | 42584.7 | Computed successfully. Mean diff=42584.7, median diff=-0.0246952. 95% bootstrap CI for mean diff: [-169.416, 127817]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 42584.7 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 42584.7 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.462554 | 1 | no | NA | 42584.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42584.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.28285e-07 | 2.08044e-06 | yes | NA | 28298.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337672 | 1 | no | 0.276979 | 28298.9 | Computed successfully. Mean diff=28298.9, median diff=0.0663159. 95% bootstrap CI for mean diff: [-211.368, 85065.3]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 28298.9 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 28298.9 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.585841 | 1 | no | NA | 28298.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28298.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.952 | 0.041244 | yes | Computed successfully. |
| repeated_measures_anova | 1.0009 | 0.41637 | no | Computed successfully. |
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
