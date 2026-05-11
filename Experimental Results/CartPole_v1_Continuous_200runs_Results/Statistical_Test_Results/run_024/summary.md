# Statistical Summary: run_024.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20087e-07 | 2.08035e-06 | yes | NA | 44750.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336746 | 1 | no | 0.277531 | 44750.3 | Computed successfully. Mean diff=44750.3, median diff=0.272182. 95% bootstrap CI for mean diff: [-158.129, 134288]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44750.3 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44750.3 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426857 | 1 | no | NA | 44750.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44750.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.30222e-07 | 2.08035e-06 | yes | NA | 28555 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338293 | 1 | no | 0.276608 | 28555 | Computed successfully. Mean diff=28555, median diff=-0.0176842. 95% bootstrap CI for mean diff: [-275.564, 85923.4]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 28555 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 28555 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.627637 | 1 | no | NA | 28555 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 28555 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.24272e-07 | 2.08035e-06 | yes | NA | 41153 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337237 | 1 | no | 0.277238 | 41153 | Computed successfully. Mean diff=41153, median diff=0.0372763. 95% bootstrap CI for mean diff: [-242.733, 123608]. |
| NASH-QL | wilcoxon_signed_rank | 0.541748 | 1 | no | 0.208791 | 41153 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41153 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.533747 | 1 | no | NA | 41153 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41153 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.31558e-07 | 2.08035e-06 | yes | NA | 27622.5 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338145 | 1 | no | 0.276696 | 27622.5 | Computed successfully. Mean diff=27622.5, median diff=-0.0911528. 95% bootstrap CI for mean diff: [-265.365, 83103.9]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 27622.5 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 27622.5 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.592541 | 1 | no | NA | 27622.5 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 27622.5 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.9846 | 0.0113512 | yes | Computed successfully. |
| repeated_measures_anova | 1.00049 | 0.416586 | no | Computed successfully. |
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
