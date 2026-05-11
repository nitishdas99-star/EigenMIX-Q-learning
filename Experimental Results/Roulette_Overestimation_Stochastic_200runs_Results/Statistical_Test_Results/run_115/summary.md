# Statistical Summary: run_115.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.61072e-07 | 2.24429e-06 | yes | NA | -87.7825 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.32848 | 1 | no | -0.282515 | -87.7825 | Computed successfully. Mean diff=-87.7825, median diff=-0.00148928. 95% bootstrap CI for mean diff: [-260.954, -0.0243471]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.487793 | no | -0.384615 | -87.7825 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | -0.230769 | -87.7825 | Wins=5, losses=8, ties=0. |
| EAC-TD3 | permutation_test | 0.136086 | 0.272173 | no | NA | -87.7825 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | -87.7825 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 6.79985e-07 | 2.24429e-06 | yes | NA | -161.284 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.313671 | 1 | no | -0.291679 | -161.284 | Computed successfully. Mean diff=-161.284, median diff=-0.0404749. 95% bootstrap CI for mean diff: [-474.478, -0.0986265]. |
| TPN | wilcoxon_signed_rank | 0.109863 | 0.32959 | no | -0.516484 | -161.284 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | -161.284 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.0554945 | 0.166483 | no | NA | -161.284 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | -161.284 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 8.32781e-07 | 2.24429e-06 | yes | NA | -113.63 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.297281 | 1 | no | -0.302204 | -113.63 | Computed successfully. Mean diff=-113.63, median diff=-0.4. 95% bootstrap CI for mean diff: [-327.507, -0.335533]. |
| NASH-QL | wilcoxon_signed_rank | 0.0166016 | 0.0664062 | no | -0.736264 | -113.63 | Computed successfully. |
| NASH-QL | sign_test | 0.0922852 | 0.369141 | no | -0.538462 | -113.63 | Wins=3, losses=10, ties=0. |
| NASH-QL | permutation_test | 0.0127987 | 0.0511949 | no | NA | -113.63 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | -113.63 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.89077e-07 | 2.24429e-06 | yes | NA | -150.989 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.346546 | 1 | no | -0.271736 | -150.989 | Computed successfully. Mean diff=-150.989, median diff=-5.792e-05. 95% bootstrap CI for mean diff: [-461.459, 8.31749]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 0.786865 | no | 0.0989011 | -150.989 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | -150.989 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.882412 | 0.882412 | no | NA | -150.989 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | -150.989 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 3.67611 | 0.45161 | no | Computed successfully. |
| repeated_measures_anova | 1.03871 | 0.397097 | no | Computed successfully. |
| chi_square_contingency | NA | NA | no | Skipped: negative values detected. |
| two_proportion_z_test | NA | NA | no | Skipped: denominator information not provided in metric-style CSV. |

## Data Quality

- Missing technique cells: `0`
- Non-numeric technique cells: `0`
- Rows dropped per comparison:
  - `EAC-TD3`: `0`
  - `TPN`: `0`
  - `NASH-QL`: `0`
  - `HetUp-QL`: `0`
