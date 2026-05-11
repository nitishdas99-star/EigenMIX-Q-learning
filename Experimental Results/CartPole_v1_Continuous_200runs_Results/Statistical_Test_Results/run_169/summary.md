# Statistical Summary: run_169.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16167e-07 | 2.06467e-06 | yes | NA | 67198 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337485 | 1 | no | 0.27709 | 67198 | Computed successfully. Mean diff=67198, median diff=0.629511. 95% bootstrap CI for mean diff: [-317.585, 201846]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67198 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67198 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.527547 | 1 | no | NA | 67198 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67198 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19706e-07 | 2.06467e-06 | yes | NA | 47553.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338609 | 1 | no | 0.27642 | 47553.3 | Computed successfully. Mean diff=47553.3, median diff=-1.568. 95% bootstrap CI for mean diff: [-402.345, 143099]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 47553.3 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 47553.3 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.813819 | 1 | no | NA | 47553.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47553.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16586e-07 | 2.06467e-06 | yes | NA | 64017.8 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337605 | 1 | no | 0.277018 | 64017.8 | Computed successfully. Mean diff=64017.8, median diff=-0.0587105. 95% bootstrap CI for mean diff: [-330.186, 192332]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 64017.8 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 64017.8 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.532747 | 1 | no | NA | 64017.8 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64017.8 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19449e-07 | 2.06467e-06 | yes | NA | 50089.6 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338405 | 1 | no | 0.276542 | 50089.6 | Computed successfully. Mean diff=50089.6, median diff=-0.098933. 95% bootstrap CI for mean diff: [-387.692, 150683]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 50089.6 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 50089.6 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.716128 | 1 | no | NA | 50089.6 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50089.6 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.272 | 0.0360868 | yes | Computed successfully. |
| repeated_measures_anova | 0.997477 | 0.418152 | no | Computed successfully. |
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
