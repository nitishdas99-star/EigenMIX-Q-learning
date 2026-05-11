# Statistical Summary: run_139.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.19975e-07 | 2.0799e-06 | yes | NA | 44824.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336777 | 1 | no | 0.277512 | 44824.6 | Computed successfully. Mean diff=44824.6, median diff=0.269375. 95% bootstrap CI for mean diff: [-161.491, 134516]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44824.6 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44824.6 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422958 | 1 | no | NA | 44824.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44824.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28865e-07 | 2.0799e-06 | yes | NA | 27392.4 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337956 | 1 | no | 0.276809 | 27392.4 | Computed successfully. Mean diff=27392.4, median diff=0.0753033. 95% bootstrap CI for mean diff: [-225.639, 82373.9]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 27392.4 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 27392.4 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.610239 | 1 | no | NA | 27392.4 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27392.4 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21159e-07 | 2.0799e-06 | yes | NA | 41314.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336895 | 1 | no | 0.277442 | 41314.3 | Computed successfully. Mean diff=41314.3, median diff=0.0185583. 95% bootstrap CI for mean diff: [-172.231, 124008]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 41314.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41314.3 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.463154 | 1 | no | NA | 41314.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41314.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27646e-07 | 2.0799e-06 | yes | NA | 29779.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337704 | 1 | no | 0.276959 | 29779.4 | Computed successfully. Mean diff=29779.4, median diff=-0.0278647. 95% bootstrap CI for mean diff: [-218.153, 89514.4]. |
| HetUp-QL | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 29779.4 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 29779.4 | Wins=5, losses=8, ties=0. |
| HetUp-QL | permutation_test | 0.59574 | 1 | no | NA | 29779.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 29779.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.8 | 0.0122955 | yes | Computed successfully. |
| repeated_measures_anova | 1.00099 | 0.416325 | no | Computed successfully. |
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
