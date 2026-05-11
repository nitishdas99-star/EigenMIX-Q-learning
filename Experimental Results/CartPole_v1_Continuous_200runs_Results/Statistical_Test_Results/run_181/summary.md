# Statistical Summary: run_181.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20213e-07 | 2.08085e-06 | yes | NA | 44373.2 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336746 | 1 | no | 0.277531 | 44373.2 | Computed successfully. Mean diff=44373.2, median diff=0.446282. 95% bootstrap CI for mean diff: [-158.439, 133157]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.216309 | 0.865234 | no | 0.406593 | 44373.2 | Computed successfully. |
| EAC-TD3 | sign_test | 0.266846 | 1 | no | 0.384615 | 44373.2 | Wins=9, losses=4, ties=0. |
| EAC-TD3 | permutation_test | 0.424958 | 1 | no | NA | 44373.2 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44373.2 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.2863e-07 | 2.08085e-06 | yes | NA | 27349.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337904 | 1 | no | 0.27684 | 27349.7 | Computed successfully. Mean diff=27349.7, median diff=0.171128. 95% bootstrap CI for mean diff: [-220.455, 82238.8]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 27349.7 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 27349.7 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.60044 | 1 | no | NA | 27349.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27349.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21207e-07 | 2.08085e-06 | yes | NA | 41492.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336852 | 1 | no | 0.277468 | 41492.6 | Computed successfully. Mean diff=41492.6, median diff=0.0545984. 95% bootstrap CI for mean diff: [-168.198, 124536]. |
| NASH-QL | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 41492.6 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 41492.6 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.444356 | 1 | no | NA | 41492.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41492.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.28566e-07 | 2.08085e-06 | yes | NA | 28445.8 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337691 | 1 | no | 0.276967 | 28445.8 | Computed successfully. Mean diff=28445.8, median diff=0.252481. 95% bootstrap CI for mean diff: [-214.169, 85507.8]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 28445.8 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 28445.8 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.585841 | 1 | no | NA | 28445.8 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28445.8 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.184 | 0.0104109 | yes | Computed successfully. |
| repeated_measures_anova | 1.0012 | 0.416216 | no | Computed successfully. |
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
