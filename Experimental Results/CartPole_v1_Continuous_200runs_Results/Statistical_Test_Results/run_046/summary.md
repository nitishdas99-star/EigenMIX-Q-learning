# Statistical Summary: run_046.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16041e-07 | 2.06417e-06 | yes | NA | 67795.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337486 | 1 | no | 0.277089 | 67795.6 | Computed successfully. Mean diff=67795.6, median diff=0.262521. 95% bootstrap CI for mean diff: [-318.412, 203639]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 67795.6 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67795.6 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.530147 | 1 | no | NA | 67795.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67795.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18408e-07 | 2.06417e-06 | yes | NA | 51373.9 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338472 | 1 | no | 0.276501 | 51373.9 | Computed successfully. Mean diff=51373.9, median diff=-0.159439. 95% bootstrap CI for mean diff: [-401.508, 154556]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 51373.9 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 51373.9 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.813419 | 1 | no | NA | 51373.9 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 51373.9 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16455e-07 | 2.06417e-06 | yes | NA | 64660.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337606 | 1 | no | 0.277018 | 64660.5 | Computed successfully. Mean diff=64660.5, median diff=-0.0718811. 95% bootstrap CI for mean diff: [-330.505, 194261]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 64660.5 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 64660.5 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534447 | 1 | no | NA | 64660.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64660.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17929e-07 | 2.06417e-06 | yes | NA | 55722.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338295 | 1 | no | 0.276607 | 55722.4 | Computed successfully. Mean diff=55722.4, median diff=0.0507473. 95% bootstrap CI for mean diff: [-390.951, 167588]. |
| HetUp-QL | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 55722.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 55722.4 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.751925 | 1 | no | NA | 55722.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 55722.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.272 | 0.0360868 | yes | Computed successfully. |
| repeated_measures_anova | 0.997189 | 0.418302 | no | Computed successfully. |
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
