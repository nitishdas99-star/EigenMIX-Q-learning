# Statistical Summary: run_144.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16165e-07 | 2.06466e-06 | yes | NA | 67198 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337485 | 1 | no | 0.27709 | 67198 | Computed successfully. Mean diff=67198, median diff=0.558958. 95% bootstrap CI for mean diff: [-317.46, 201846]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67198 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67198 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.527647 | 1 | no | NA | 67198 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67198 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19736e-07 | 2.06466e-06 | yes | NA | 47553.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338607 | 1 | no | 0.276421 | 47553.6 | Computed successfully. Mean diff=47553.6, median diff=-1.568. 95% bootstrap CI for mean diff: [-401.597, 143100]. |
| TPN | wilcoxon_signed_rank | 0.541748 | 1 | no | -0.208791 | 47553.6 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 47553.6 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.814119 | 1 | no | NA | 47553.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47553.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.1657e-07 | 2.06466e-06 | yes | NA | 64018.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337601 | 1 | no | 0.27702 | 64018.3 | Computed successfully. Mean diff=64018.3, median diff=0.0160271. 95% bootstrap CI for mean diff: [-329.906, 192332]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 64018.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 64018.3 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.532647 | 1 | no | NA | 64018.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64018.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19179e-07 | 2.06466e-06 | yes | NA | 50094.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33836 | 1 | no | 0.276569 | 50094.1 | Computed successfully. Mean diff=50094.1, median diff=0.126399. 95% bootstrap CI for mean diff: [-387.435, 150689]. |
| HetUp-QL | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 50094.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 50094.1 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.714229 | 1 | no | NA | 50094.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50094.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 8.768 | 0.0671673 | no | Computed successfully. |
| repeated_measures_anova | 0.997499 | 0.41814 | no | Computed successfully. |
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
