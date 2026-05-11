# Statistical Summary: run_048.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16152e-07 | 2.06461e-06 | yes | NA | 67197.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337491 | 1 | no | 0.277087 | 67197.3 | Computed successfully. Mean diff=67197.3, median diff=0.550052. 95% bootstrap CI for mean diff: [-318.571, 201844]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 67197.3 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67197.3 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.529447 | 1 | no | NA | 67197.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67197.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18634e-07 | 2.06461e-06 | yes | NA | 51186.8 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338522 | 1 | no | 0.276472 | 51186.8 | Computed successfully. Mean diff=51186.8, median diff=-1.568. 95% bootstrap CI for mean diff: [-404.696, 154004]. |
| TPN | wilcoxon_signed_rank | 0.541748 | 1 | no | -0.208791 | 51186.8 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 51186.8 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.814219 | 1 | no | NA | 51186.8 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 51186.8 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16493e-07 | 2.06461e-06 | yes | NA | 64414.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337608 | 1 | no | 0.277016 | 64414.1 | Computed successfully. Mean diff=64414.1, median diff=-0.0118653. 95% bootstrap CI for mean diff: [-330.797, 193522]. |
| NASH-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 64414.1 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 64414.1 | Wins=5, losses=8, ties=0. |
| NASH-QL | permutation_test | 0.534747 | 1 | no | NA | 64414.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64414.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19308e-07 | 2.06461e-06 | yes | NA | 50510.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338417 | 1 | no | 0.276535 | 50510.4 | Computed successfully. Mean diff=50510.4, median diff=-0.016591. 95% bootstrap CI for mean diff: [-390.518, 151950]. |
| HetUp-QL | wilcoxon_signed_rank | 0.946045 | 1 | no | 0.032967 | 50510.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 50510.4 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.747325 | 1 | no | NA | 50510.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50510.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.792 | 0.044081 | yes | Computed successfully. |
| repeated_measures_anova | 0.997289 | 0.41825 | no | Computed successfully. |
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
