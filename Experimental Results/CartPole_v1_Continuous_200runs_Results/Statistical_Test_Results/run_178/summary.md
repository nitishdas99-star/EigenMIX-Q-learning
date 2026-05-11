# Statistical Summary: run_178.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16139e-07 | 2.06455e-06 | yes | NA | 67196.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337494 | 1 | no | 0.277084 | 67196.8 | Computed successfully. Mean diff=67196.8, median diff=0.574336. 95% bootstrap CI for mean diff: [-319.148, 201843]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 67196.8 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67196.8 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.529347 | 1 | no | NA | 67196.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67196.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19453e-07 | 2.06455e-06 | yes | NA | 48118.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.3386 | 1 | no | 0.276426 | 48118.1 | Computed successfully. Mean diff=48118.1, median diff=-1.568. 95% bootstrap CI for mean diff: [-403.362, 144795]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 48118.1 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 48118.1 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.817818 | 1 | no | NA | 48118.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 48118.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16405e-07 | 2.06455e-06 | yes | NA | 64634.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337602 | 1 | no | 0.27702 | 64634.6 | Computed successfully. Mean diff=64634.6, median diff=0.00778897. 95% bootstrap CI for mean diff: [-330.644, 194182]. |
| NASH-QL | wilcoxon_signed_rank | 0.541748 | 1 | no | 0.208791 | 64634.6 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 64634.6 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.533547 | 1 | no | NA | 64634.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64634.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18326e-07 | 2.06455e-06 | yes | NA | 54086.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338339 | 1 | no | 0.276581 | 54086.7 | Computed successfully. Mean diff=54086.7, median diff=0.177608. 95% bootstrap CI for mean diff: [-391.81, 162683]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 54086.7 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 54086.7 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.755124 | 1 | no | NA | 54086.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 54086.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 6.72 | 0.151446 | no | Computed successfully. |
| repeated_measures_anova | 0.99732 | 0.418234 | no | Computed successfully. |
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
