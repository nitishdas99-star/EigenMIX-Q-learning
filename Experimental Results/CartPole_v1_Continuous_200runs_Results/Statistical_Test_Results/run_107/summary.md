# Statistical Summary: run_107.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16161e-07 | 2.06464e-06 | yes | NA | 67198.2 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337484 | 1 | no | 0.277091 | 67198.2 | Computed successfully. Mean diff=67198.2, median diff=0.748272. 95% bootstrap CI for mean diff: [-317.427, 201846]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67198.2 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67198.2 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.527947 | 1 | no | NA | 67198.2 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67198.2 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.1971e-07 | 2.06464e-06 | yes | NA | 47553.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338612 | 1 | no | 0.276419 | 47553.1 | Computed successfully. Mean diff=47553.1, median diff=-1.568. 95% bootstrap CI for mean diff: [-403.229, 143099]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 47553.1 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 47553.1 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.813819 | 1 | no | NA | 47553.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47553.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16597e-07 | 2.06464e-06 | yes | NA | 64017.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337607 | 1 | no | 0.277017 | 64017.5 | Computed successfully. Mean diff=64017.5, median diff=0.133882. 95% bootstrap CI for mean diff: [-330.144, 192332]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 64017.5 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 64017.5 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.532847 | 1 | no | NA | 64017.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64017.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19464e-07 | 2.06464e-06 | yes | NA | 50089.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338409 | 1 | no | 0.276539 | 50089.2 | Computed successfully. Mean diff=50089.2, median diff=0.0414547. 95% bootstrap CI for mean diff: [-387.963, 150683]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 50089.2 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 50089.2 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.720828 | 1 | no | NA | 50089.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50089.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.632 | 0.0471045 | yes | Computed successfully. |
| repeated_measures_anova | 0.997475 | 0.418153 | no | Computed successfully. |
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
