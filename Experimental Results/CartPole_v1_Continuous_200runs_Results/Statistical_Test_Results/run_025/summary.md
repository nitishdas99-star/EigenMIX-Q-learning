# Statistical Summary: run_025.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16075e-07 | 2.06109e-06 | yes | NA | 67833.9 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337475 | 1 | no | 0.277096 | 67833.9 | Computed successfully. Mean diff=67833.9, median diff=0.556641. 95% bootstrap CI for mean diff: [-317.397, 203750]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 67833.9 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67833.9 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.516048 | 1 | no | NA | 67833.9 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67833.9 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.16759e-07 | 2.06109e-06 | yes | NA | 49481.9 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338113 | 1 | no | 0.276716 | 49481.9 | Computed successfully. Mean diff=49481.9, median diff=0.289437. 95% bootstrap CI for mean diff: [-301.121, 148769]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 49481.9 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 49481.9 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.724328 | 1 | no | NA | 49481.9 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 49481.9 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.15273e-07 | 2.06109e-06 | yes | NA | 64540.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337437 | 1 | no | 0.277118 | 64540.5 | Computed successfully. Mean diff=64540.5, median diff=0.118486. 95% bootstrap CI for mean diff: [-269.446, 193838]. |
| NASH-QL | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 64540.5 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 64540.5 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.532147 | 1 | no | NA | 64540.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64540.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1617e-07 | 2.06109e-06 | yes | NA | 54707.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337922 | 1 | no | 0.276829 | 54707.9 | Computed successfully. Mean diff=54707.9, median diff=0.179191. 95% bootstrap CI for mean diff: [-288.078, 164426]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 54707.9 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 54707.9 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.689831 | 1 | no | NA | 54707.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 54707.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 7.81538 | 0.0985798 | no | Computed successfully. |
| repeated_measures_anova | 0.997871 | 0.417947 | no | Computed successfully. |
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
