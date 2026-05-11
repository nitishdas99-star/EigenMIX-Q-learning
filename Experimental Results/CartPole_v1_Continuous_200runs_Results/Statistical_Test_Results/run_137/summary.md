# Statistical Summary: run_137.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16065e-07 | 2.06426e-06 | yes | NA | 67758.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337481 | 1 | no | 0.277092 | 67758.5 | Computed successfully. Mean diff=67758.5, median diff=0.564071. 95% bootstrap CI for mean diff: [-317.476, 203527]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 67758.5 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67758.5 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.524348 | 1 | no | NA | 67758.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67758.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18976e-07 | 2.06426e-06 | yes | NA | 49298.9 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338441 | 1 | no | 0.27652 | 49298.9 | Computed successfully. Mean diff=49298.9, median diff=-0.02144. 95% bootstrap CI for mean diff: [-394.212, 148313]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 49298.9 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 49298.9 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.736426 | 1 | no | NA | 49298.9 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 49298.9 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16343e-07 | 2.06426e-06 | yes | NA | 65247.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337595 | 1 | no | 0.277024 | 65247.1 | Computed successfully. Mean diff=65247.1, median diff=0.044164. 95% bootstrap CI for mean diff: [-329.524, 196020]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 65247.1 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 65247.1 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.533047 | 1 | no | NA | 65247.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65247.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18805e-07 | 2.06426e-06 | yes | NA | 51023.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338315 | 1 | no | 0.276595 | 51023.2 | Computed successfully. Mean diff=51023.2, median diff=0.00898833. 95% bootstrap CI for mean diff: [-385.955, 153471]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 51023.2 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 51023.2 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.675832 | 1 | no | NA | 51023.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 51023.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.7132 | 0.0127657 | yes | Computed successfully. |
| repeated_measures_anova | 0.997495 | 0.418142 | no | Computed successfully. |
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
