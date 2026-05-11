# Statistical Summary: run_165.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20199e-07 | 2.08079e-06 | yes | NA | 44229.2 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336773 | 1 | no | 0.277515 | 44229.2 | Computed successfully. Mean diff=44229.2, median diff=0.296747. 95% bootstrap CI for mean diff: [-161.472, 132730]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44229.2 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44229.2 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426557 | 1 | no | NA | 44229.2 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44229.2 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.29688e-07 | 2.08079e-06 | yes | NA | 26119.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337999 | 1 | no | 0.276783 | 26119.6 | Computed successfully. Mean diff=26119.6, median diff=-0.101329. 95% bootstrap CI for mean diff: [-224.8, 78554.9]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 26119.6 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 26119.6 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.60084 | 1 | no | NA | 26119.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 26119.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21213e-07 | 2.08079e-06 | yes | NA | 41099.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33687 | 1 | no | 0.277457 | 41099.1 | Computed successfully. Mean diff=41099.1, median diff=0.00248656. 95% bootstrap CI for mean diff: [-170.115, 123358]. |
| NASH-QL | wilcoxon_signed_rank | 0.541748 | 1 | no | 0.208791 | 41099.1 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41099.1 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.462854 | 1 | no | NA | 41099.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41099.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27704e-07 | 2.08079e-06 | yes | NA | 29393.6 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337789 | 1 | no | 0.276909 | 29393.6 | Computed successfully. Mean diff=29393.6, median diff=-0.0336161. 95% bootstrap CI for mean diff: [-220.722, 88364.4]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 29393.6 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 29393.6 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.59534 | 1 | no | NA | 29393.6 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 29393.6 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.8 | 0.0122955 | yes | Computed successfully. |
| repeated_measures_anova | 1.0011 | 0.416264 | no | Computed successfully. |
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
