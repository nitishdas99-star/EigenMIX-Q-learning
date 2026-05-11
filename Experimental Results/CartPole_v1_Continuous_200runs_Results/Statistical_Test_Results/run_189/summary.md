# Statistical Summary: run_189.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16138e-07 | 2.06455e-06 | yes | NA | 67196.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337495 | 1 | no | 0.277084 | 67196.7 | Computed successfully. Mean diff=67196.7, median diff=0.360178. 95% bootstrap CI for mean diff: [-319.205, 201843]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 67196.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67196.7 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.529347 | 1 | no | NA | 67196.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67196.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18904e-07 | 2.06455e-06 | yes | NA | 49791.9 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338543 | 1 | no | 0.27646 | 49791.9 | Computed successfully. Mean diff=49791.9, median diff=-1.568. 95% bootstrap CI for mean diff: [-403.83, 149815]. |
| TPN | wilcoxon_signed_rank | 0.454834 | 1 | no | -0.252747 | 49791.9 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 49791.9 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.814919 | 1 | no | NA | 49791.9 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 49791.9 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16298e-07 | 2.06455e-06 | yes | NA | 65251.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337599 | 1 | no | 0.277022 | 65251.1 | Computed successfully. Mean diff=65251.1, median diff=-0.048705. 95% bootstrap CI for mean diff: [-330.8, 196032]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 65251.1 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 65251.1 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534347 | 1 | no | NA | 65251.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65251.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17746e-07 | 2.06455e-06 | yes | NA | 55144.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338242 | 1 | no | 0.276639 | 55144.9 | Computed successfully. Mean diff=55144.9, median diff=0.0620385. 95% bootstrap CI for mean diff: [-388.743, 165839]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 55144.9 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 55144.9 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.69963 | 1 | no | NA | 55144.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 55144.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 14.656 | 0.00547055 | yes | Computed successfully. |
| repeated_measures_anova | 0.997286 | 0.418252 | no | Computed successfully. |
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
