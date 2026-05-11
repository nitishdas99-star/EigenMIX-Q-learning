# Statistical Summary: run_132.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20041e-07 | 2.08017e-06 | yes | NA | 44763 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336759 | 1 | no | 0.277523 | 44763 | Computed successfully. Mean diff=44763, median diff=0.535256. 95% bootstrap CI for mean diff: [-160.357, 134328]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44763 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44763 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.423158 | 1 | no | NA | 44763 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44763 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.26197e-07 | 2.08017e-06 | yes | NA | 29877.9 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337911 | 1 | no | 0.276836 | 29877.9 | Computed successfully. Mean diff=29877.9, median diff=-0.0521513. 95% bootstrap CI for mean diff: [-225.371, 89832.9]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 29877.9 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 29877.9 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.624038 | 1 | no | NA | 29877.9 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 29877.9 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20857e-07 | 2.08017e-06 | yes | NA | 42190.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336859 | 1 | no | 0.277464 | 42190.4 | Computed successfully. Mean diff=42190.4, median diff=0.0381875. 95% bootstrap CI for mean diff: [-168.795, 126630]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 42190.4 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 42190.4 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.454155 | 1 | no | NA | 42190.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42190.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.24975e-07 | 2.08017e-06 | yes | NA | 32565.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337788 | 1 | no | 0.276909 | 32565.7 | Computed successfully. Mean diff=32565.7, median diff=-0.0418055. 95% bootstrap CI for mean diff: [-225.544, 97892.2]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 32565.7 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 32565.7 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.620938 | 1 | no | NA | 32565.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32565.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.552 | 0.021013 | yes | Computed successfully. |
| repeated_measures_anova | 1.00076 | 0.416442 | no | Computed successfully. |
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
