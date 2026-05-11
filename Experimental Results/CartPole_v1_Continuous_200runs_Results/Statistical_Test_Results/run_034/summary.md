# Statistical Summary: run_034.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16168e-07 | 2.06467e-06 | yes | NA | 67198 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337485 | 1 | no | 0.27709 | 67198 | Computed successfully. Mean diff=67198, median diff=0.473263. 95% bootstrap CI for mean diff: [-317.618, 201846]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 67198 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67198 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.529347 | 1 | no | NA | 67198 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67198 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19622e-07 | 2.06467e-06 | yes | NA | 47554.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338597 | 1 | no | 0.276427 | 47554.5 | Computed successfully. Mean diff=47554.5, median diff=-1.568. 95% bootstrap CI for mean diff: [-402.484, 143101]. |
| TPN | wilcoxon_signed_rank | 0.541748 | 1 | no | -0.208791 | 47554.5 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 47554.5 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.814219 | 1 | no | NA | 47554.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47554.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16568e-07 | 2.06467e-06 | yes | NA | 64018.2 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337602 | 1 | no | 0.27702 | 64018.2 | Computed successfully. Mean diff=64018.2, median diff=-0.0014142. 95% bootstrap CI for mean diff: [-329.712, 192332]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 64018.2 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 64018.2 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.533947 | 1 | no | NA | 64018.2 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64018.2 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19251e-07 | 2.06467e-06 | yes | NA | 50093.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338369 | 1 | no | 0.276563 | 50093.2 | Computed successfully. Mean diff=50093.2, median diff=-0.0585624. 95% bootstrap CI for mean diff: [-387.796, 150686]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 50093.2 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 50093.2 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.718728 | 1 | no | NA | 50093.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50093.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.488 | 0.0215938 | yes | Computed successfully. |
| repeated_measures_anova | 0.997495 | 0.418143 | no | Computed successfully. |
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
