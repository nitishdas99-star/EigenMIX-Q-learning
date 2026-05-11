# Statistical Summary: run_037.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16166e-07 | 2.06467e-06 | yes | NA | 67198 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337485 | 1 | no | 0.27709 | 67198 | Computed successfully. Mean diff=67198, median diff=0.377583. 95% bootstrap CI for mean diff: [-317.593, 201846]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67198 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67198 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.528447 | 1 | no | NA | 67198 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67198 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19802e-07 | 2.06467e-06 | yes | NA | 47552.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338622 | 1 | no | 0.276412 | 47552.1 | Computed successfully. Mean diff=47552.1, median diff=-1.568. 95% bootstrap CI for mean diff: [-402.698, 143099]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 47552.1 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 47552.1 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.813819 | 1 | no | NA | 47552.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47552.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16595e-07 | 2.06467e-06 | yes | NA | 64017.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337608 | 1 | no | 0.277017 | 64017.4 | Computed successfully. Mean diff=64017.4, median diff=0.0249838. 95% bootstrap CI for mean diff: [-330.302, 192332]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 64017.4 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 64017.4 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.533047 | 1 | no | NA | 64017.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64017.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1914e-07 | 2.06467e-06 | yes | NA | 50095 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338351 | 1 | no | 0.276573 | 50095 | Computed successfully. Mean diff=50095, median diff=0.0224173. 95% bootstrap CI for mean diff: [-387.888, 150689]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 50095 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 50095 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.69613 | 1 | no | NA | 50095 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50095 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.056 | 0.0597149 | no | Computed successfully. |
| repeated_measures_anova | 0.997488 | 0.418146 | no | Computed successfully. |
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
