# Statistical Summary: run_094.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.1615e-07 | 2.0646e-06 | yes | NA | 66984.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337505 | 1 | no | 0.277078 | 66984.7 | Computed successfully. Mean diff=66984.7, median diff=0.332656. 95% bootstrap CI for mean diff: [-320.38, 201208]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 66984.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.266846 | 1 | no | 0.384615 | 66984.7 | Wins=9, losses=4, ties=0. |
| EAC-TD3 | permutation_test | 0.527947 | 1 | no | NA | 66984.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 66984.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19776e-07 | 2.0646e-06 | yes | NA | 47337.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338673 | 1 | no | 0.276382 | 47337.6 | Computed successfully. Mean diff=47337.6, median diff=-1.568. 95% bootstrap CI for mean diff: [-406.546, 142463]. |
| TPN | wilcoxon_signed_rank | 0.541748 | 1 | no | -0.208791 | 47337.6 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 47337.6 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.845715 | 1 | no | NA | 47337.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47337.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16398e-07 | 2.0646e-06 | yes | NA | 64604.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337615 | 1 | no | 0.277012 | 64604.3 | Computed successfully. Mean diff=64604.3, median diff=0.0148572. 95% bootstrap CI for mean diff: [-332.842, 194094]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 64604.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 64604.3 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.533447 | 1 | no | NA | 64604.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64604.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1943e-07 | 2.0646e-06 | yes | NA | 49875.8 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338452 | 1 | no | 0.276514 | 49875.8 | Computed successfully. Mean diff=49875.8, median diff=0.0911733. 95% bootstrap CI for mean diff: [-393.318, 150051]. |
| HetUp-QL | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 49875.8 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 49875.8 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.759324 | 1 | no | NA | 49875.8 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 49875.8 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 15.712 | 0.003431 | yes | Computed successfully. |
| repeated_measures_anova | 0.997421 | 0.418181 | no | Computed successfully. |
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
