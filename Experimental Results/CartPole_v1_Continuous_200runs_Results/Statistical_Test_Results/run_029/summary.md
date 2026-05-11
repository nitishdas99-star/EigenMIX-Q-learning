# Statistical Summary: run_029.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16156e-07 | 2.06463e-06 | yes | NA | 67271.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337483 | 1 | no | 0.277091 | 67271.5 | Computed successfully. Mean diff=67271.5, median diff=0.447076. 95% bootstrap CI for mean diff: [-318.237, 202065]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 67271.5 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67271.5 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.516348 | 1 | no | NA | 67271.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67271.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18181e-07 | 2.06463e-06 | yes | NA | 53813.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338329 | 1 | no | 0.276587 | 53813.3 | Computed successfully. Mean diff=53813.3, median diff=0.0776. 95% bootstrap CI for mean diff: [-391.766, 161858]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 53813.3 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 53813.3 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.740326 | 1 | no | NA | 53813.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 53813.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16495e-07 | 2.06463e-06 | yes | NA | 64461 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337602 | 1 | no | 0.27702 | 64461 | Computed successfully. Mean diff=64461, median diff=-0.0101621. 95% bootstrap CI for mean diff: [-330.022, 193661]. |
| NASH-QL | wilcoxon_signed_rank | 0.541748 | 1 | no | 0.208791 | 64461 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 64461 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.532447 | 1 | no | NA | 64461 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64461 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.194e-07 | 2.06463e-06 | yes | NA | 50654.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338274 | 1 | no | 0.27662 | 50654.2 | Computed successfully. Mean diff=50654.2, median diff=0.157195. 95% bootstrap CI for mean diff: [-380.621, 152353]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 50654.2 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 50654.2 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.670733 | 1 | no | NA | 50654.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50654.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 7.44615 | 0.114107 | no | Computed successfully. |
| repeated_measures_anova | 0.997312 | 0.418238 | no | Computed successfully. |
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
