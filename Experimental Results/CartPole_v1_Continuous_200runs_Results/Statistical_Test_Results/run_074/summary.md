# Statistical Summary: run_074.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16105e-07 | 2.05589e-06 | yes | NA | 67655.1 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337481 | 1 | no | 0.277093 | 67655.1 | Computed successfully. Mean diff=67655.1, median diff=0.486575. 95% bootstrap CI for mean diff: [-318.113, 203215]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67655.1 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67655.1 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.521148 | 1 | no | NA | 67655.1 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67655.1 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18686e-07 | 2.05589e-06 | yes | NA | 50702.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338362 | 1 | no | 0.276567 | 50702.3 | Computed successfully. Mean diff=50702.3, median diff=0.126212. 95% bootstrap CI for mean diff: [-373.171, 152510]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 50702.3 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 50702.3 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.743826 | 1 | no | NA | 50702.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 50702.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.13972e-07 | 2.05589e-06 | yes | NA | 64869.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337285 | 1 | no | 0.277209 | 64869.5 | Computed successfully. Mean diff=64869.5, median diff=0.0649761. 95% bootstrap CI for mean diff: [-213.553, 194768]. |
| NASH-QL | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 64869.5 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 64869.5 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.531247 | 1 | no | NA | 64869.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64869.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.16032e-07 | 2.05589e-06 | yes | NA | 53761 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33789 | 1 | no | 0.276848 | 53761 | Computed successfully. Mean diff=53761, median diff=0.0598188. 95% bootstrap CI for mean diff: [-282.288, 161575]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 53761 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 53761 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.662734 | 1 | no | NA | 53761 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 53761 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 6.89231 | 0.14169 | no | Computed successfully. |
| repeated_measures_anova | 0.998046 | 0.417856 | no | Computed successfully. |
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
