# Statistical Summary: run_085.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16164e-07 | 2.06466e-06 | yes | NA | 67198 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337485 | 1 | no | 0.27709 | 67198 | Computed successfully. Mean diff=67198, median diff=0.576668. 95% bootstrap CI for mean diff: [-317.482, 201846]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 67198 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67198 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.529747 | 1 | no | NA | 67198 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67198 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19776e-07 | 2.06466e-06 | yes | NA | 47551.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338627 | 1 | no | 0.27641 | 47551.7 | Computed successfully. Mean diff=47551.7, median diff=-1.568. 95% bootstrap CI for mean diff: [-403.02, 143098]. |
| TPN | wilcoxon_signed_rank | 0.454834 | 1 | no | -0.252747 | 47551.7 | Computed successfully. |
| TPN | sign_test | 0.266846 | 1 | no | -0.384615 | 47551.7 | Wins=4, losses=9, ties=0. |
| TPN | permutation_test | 0.817718 | 1 | no | NA | 47551.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47551.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16557e-07 | 2.06466e-06 | yes | NA | 64018.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.3376 | 1 | no | 0.277021 | 64018.4 | Computed successfully. Mean diff=64018.4, median diff=0.0318929. 95% bootstrap CI for mean diff: [-329.208, 192333]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 64018.4 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 64018.4 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.530847 | 1 | no | NA | 64018.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64018.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19497e-07 | 2.06466e-06 | yes | NA | 50087.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338424 | 1 | no | 0.27653 | 50087.7 | Computed successfully. Mean diff=50087.7, median diff=0.049394. 95% bootstrap CI for mean diff: [-390.204, 150682]. |
| HetUp-QL | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 50087.7 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 50087.7 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.744726 | 1 | no | NA | 50087.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50087.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.696 | 0.00833125 | yes | Computed successfully. |
| repeated_measures_anova | 0.997478 | 0.418151 | no | Computed successfully. |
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
