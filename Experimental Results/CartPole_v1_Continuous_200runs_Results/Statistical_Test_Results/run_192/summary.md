# Statistical Summary: run_192.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20137e-07 | 2.08055e-06 | yes | NA | 44591.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.33675 | 1 | no | 0.277528 | 44591.8 | Computed successfully. Mean diff=44591.8, median diff=0.394939. 95% bootstrap CI for mean diff: [-159.184, 133813]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44591.8 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44591.8 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426757 | 1 | no | NA | 44591.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44591.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.30436e-07 | 2.08055e-06 | yes | NA | 26197.8 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337975 | 1 | no | 0.276798 | 26197.8 | Computed successfully. Mean diff=26197.8, median diff=0.0939548. 95% bootstrap CI for mean diff: [-226.87, 78789.1]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 26197.8 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 26197.8 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.611439 | 1 | no | NA | 26197.8 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 26197.8 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20749e-07 | 2.08055e-06 | yes | NA | 42483.9 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336854 | 1 | no | 0.277466 | 42483.9 | Computed successfully. Mean diff=42483.9, median diff=-0.022536. 95% bootstrap CI for mean diff: [-167.838, 127509]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 42483.9 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 42483.9 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.447455 | 1 | no | NA | 42483.9 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42483.9 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25795e-07 | 2.08055e-06 | yes | NA | 32008 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33755 | 1 | no | 0.277051 | 32008 | Computed successfully. Mean diff=32008, median diff=-0.0489965. 95% bootstrap CI for mean diff: [-210.589, 96185.7]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 32008 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 32008 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.578542 | 1 | no | NA | 32008 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32008 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.312 | 0.00984777 | yes | Computed successfully. |
| repeated_measures_anova | 1.00114 | 0.416247 | no | Computed successfully. |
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
