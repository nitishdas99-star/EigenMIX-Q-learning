# Statistical Summary: run_145.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20222e-07 | 2.08089e-06 | yes | NA | 44252.1 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336762 | 1 | no | 0.277522 | 44252.1 | Computed successfully. Mean diff=44252.1, median diff=0.221569. 95% bootstrap CI for mean diff: [-160.238, 132796]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44252.1 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44252.1 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426957 | 1 | no | NA | 44252.1 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44252.1 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.3106e-07 | 2.08089e-06 | yes | NA | 24906.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338015 | 1 | no | 0.276774 | 24906.2 | Computed successfully. Mean diff=24906.2, median diff=0.0504676. 95% bootstrap CI for mean diff: [-223.212, 74912.5]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 24906.2 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 24906.2 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.60334 | 1 | no | NA | 24906.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 24906.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20928e-07 | 2.08089e-06 | yes | NA | 41878.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336871 | 1 | no | 0.277456 | 41878.5 | Computed successfully. Mean diff=41878.5, median diff=-0.0422758. 95% bootstrap CI for mean diff: [-169.823, 125695]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 41878.5 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41878.5 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.463154 | 1 | no | NA | 41878.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41878.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.24805e-07 | 2.08089e-06 | yes | NA | 32941.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337648 | 1 | no | 0.276992 | 32941.4 | Computed successfully. Mean diff=32941.4, median diff=-0.112718. 95% bootstrap CI for mean diff: [-215.911, 99001]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 32941.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 32941.4 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.587541 | 1 | no | NA | 32941.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32941.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.312 | 0.00984777 | yes | Computed successfully. |
| repeated_measures_anova | 1.00103 | 0.416303 | no | Computed successfully. |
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
