# Statistical Summary: run_059.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.82714e-07 | 2.2523e-06 | yes | NA | 27918.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.328015 | 1 | no | 0.282798 | 27918.3 | Computed successfully. Mean diff=27918.3, median diff=30.6747. 95% bootstrap CI for mean diff: [-27.941, 83032.2]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.010498 | 0.0209961 | yes | 0.78022 | 27918.3 | Computed successfully. |
| EAC-TD3 | sign_test | 0.00341797 | 0.00683594 | yes | 0.846154 | 27918.3 | Wins=12, losses=1, ties=0. |
| EAC-TD3 | permutation_test | 0.124288 | 0.126987 | no | NA | 27918.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 27918.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.89817e-07 | 2.2523e-06 | yes | NA | 20613.4 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.324032 | 1 | no | 0.285235 | 20613.4 | Computed successfully. Mean diff=20613.4, median diff=41.466. 95% bootstrap CI for mean diff: [33.2383, 61096.8]. |
| TPN | wilcoxon_signed_rank | 0.000244141 | 0.000976562 | yes | 1 | 20613.4 | Computed successfully. |
| TPN | sign_test | 0.000244141 | 0.000976562 | yes | 1 | 20613.4 | Wins=13, losses=0, ties=0. |
| TPN | permutation_test | 0.00019998 | 0.00079992 | yes | NA | 20613.4 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 20613.4 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.63075e-07 | 2.2523e-06 | yes | NA | 27570.9 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.328383 | 1 | no | 0.282574 | 27570.9 | Computed successfully. Mean diff=27570.9, median diff=25.9704. 95% bootstrap CI for mean diff: [36.9554, 82023.6]. |
| NASH-QL | wilcoxon_signed_rank | 0.0266113 | 0.0266113 | yes | 0.692308 | 27570.9 | Computed successfully. |
| NASH-QL | sign_test | 0.0224609 | 0.0224609 | yes | 0.692308 | 27570.9 | Wins=11, losses=2, ties=0. |
| NASH-QL | permutation_test | 0.0634937 | 0.126987 | no | NA | 27570.9 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 27570.9 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.70117e-07 | 2.2523e-06 | yes | NA | 20730.5 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.326634 | 1 | no | 0.283641 | 20730.5 | Computed successfully. Mean diff=20730.5, median diff=42.026. 95% bootstrap CI for mean diff: [33.3831, 61551.6]. |
| HetUp-QL | wilcoxon_signed_rank | 0.000244141 | 0.000976562 | yes | 1 | 20730.5 | Computed successfully. |
| HetUp-QL | sign_test | 0.000244141 | 0.000976562 | yes | 1 | 20730.5 | Wins=13, losses=0, ties=0. |
| HetUp-QL | permutation_test | 0.00019998 | 0.00079992 | yes | NA | 20730.5 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 20730.5 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 24.448 | 6.49452e-05 | yes | Computed successfully. |
| repeated_measures_anova | 1.04009 | 0.396411 | no | Computed successfully. |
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
