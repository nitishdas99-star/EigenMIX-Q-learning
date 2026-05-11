# Statistical Summary: run_065.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16161e-07 | 2.06464e-06 | yes | NA | 67198.2 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337484 | 1 | no | 0.277091 | 67198.2 | Computed successfully. Mean diff=67198.2, median diff=0.748272. 95% bootstrap CI for mean diff: [-317.393, 201846]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67198.2 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67198.2 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.527547 | 1 | no | NA | 67198.2 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67198.2 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19857e-07 | 2.06464e-06 | yes | NA | 47550.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338639 | 1 | no | 0.276402 | 47550.5 | Computed successfully. Mean diff=47550.5, median diff=-1.568. 95% bootstrap CI for mean diff: [-403.121, 143098]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 47550.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 47550.5 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.838616 | 1 | no | NA | 47550.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47550.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16598e-07 | 2.06464e-06 | yes | NA | 64017.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337608 | 1 | no | 0.277016 | 64017.4 | Computed successfully. Mean diff=64017.4, median diff=0.0944082. 95% bootstrap CI for mean diff: [-330.34, 192332]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 64017.4 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 64017.4 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.532847 | 1 | no | NA | 64017.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64017.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19565e-07 | 2.06464e-06 | yes | NA | 50086.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338439 | 1 | no | 0.276521 | 50086.2 | Computed successfully. Mean diff=50086.2, median diff=0.0477269. 95% bootstrap CI for mean diff: [-391.068, 150682]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 50086.2 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 50086.2 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.753525 | 1 | no | NA | 50086.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50086.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.328 | 0.0231148 | yes | Computed successfully. |
| repeated_measures_anova | 0.99746 | 0.418161 | no | Computed successfully. |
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
