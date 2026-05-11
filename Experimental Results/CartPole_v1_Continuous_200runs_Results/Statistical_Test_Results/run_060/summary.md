# Statistical Summary: run_060.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.1616e-07 | 2.06464e-06 | yes | NA | 67198.2 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337483 | 1 | no | 0.277091 | 67198.2 | Computed successfully. Mean diff=67198.2, median diff=0.748272. 95% bootstrap CI for mean diff: [-317.375, 201846]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67198.2 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67198.2 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.527547 | 1 | no | NA | 67198.2 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67198.2 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19575e-07 | 2.06464e-06 | yes | NA | 47555 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338592 | 1 | no | 0.27643 | 47555 | Computed successfully. Mean diff=47555, median diff=-1.568. 95% bootstrap CI for mean diff: [-401.997, 143101]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 47555 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 47555 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.813819 | 1 | no | NA | 47555 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47555 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16609e-07 | 2.06464e-06 | yes | NA | 64017.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33761 | 1 | no | 0.277015 | 64017.1 | Computed successfully. Mean diff=64017.1, median diff=0.153523. 95% bootstrap CI for mean diff: [-330.543, 192331]. |
| NASH-QL | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 64017.1 | Computed successfully. |
| NASH-QL | sign_test | 0.266846 | 1 | no | 0.384615 | 64017.1 | Wins=9, losses=4, ties=0. |
| NASH-QL | permutation_test | 0.530947 | 1 | no | NA | 64017.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64017.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1947e-07 | 2.06464e-06 | yes | NA | 50089 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338411 | 1 | no | 0.276538 | 50089 | Computed successfully. Mean diff=50089, median diff=0.196102. 95% bootstrap CI for mean diff: [-388.148, 150683]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 50089 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 50089 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.720128 | 1 | no | NA | 50089 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50089 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.664 | 0.0464843 | yes | Computed successfully. |
| repeated_measures_anova | 0.997472 | 0.418155 | no | Computed successfully. |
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
