# Statistical Summary: run_043.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16057e-07 | 2.06423e-06 | yes | NA | 67632.2 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337493 | 1 | no | 0.277085 | 67632.2 | Computed successfully. Mean diff=67632.2, median diff=0.301471. 95% bootstrap CI for mean diff: [-319.376, 203150]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 67632.2 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67632.2 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.528947 | 1 | no | NA | 67632.2 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67632.2 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18384e-07 | 2.06423e-06 | yes | NA | 52102.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338479 | 1 | no | 0.276498 | 52102.1 | Computed successfully. Mean diff=52102.1, median diff=0.0693013. 95% bootstrap CI for mean diff: [-402.139, 156747]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 52102.1 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 52102.1 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.79942 | 1 | no | NA | 52102.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 52102.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16287e-07 | 2.06423e-06 | yes | NA | 65428.8 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337591 | 1 | no | 0.277027 | 65428.8 | Computed successfully. Mean diff=65428.8, median diff=-0.0419349. 95% bootstrap CI for mean diff: [-330.452, 196563]. |
| NASH-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 65428.8 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 65428.8 | Wins=5, losses=8, ties=0. |
| NASH-QL | permutation_test | 0.534747 | 1 | no | NA | 65428.8 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65428.8 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1912e-07 | 2.06423e-06 | yes | NA | 50267 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338314 | 1 | no | 0.276596 | 50267 | Computed successfully. Mean diff=50267, median diff=0.0942977. 95% bootstrap CI for mean diff: [-383.644, 151197]. |
| HetUp-QL | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 50267 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 50267 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.684732 | 1 | no | NA | 50267 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50267 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 6.25 | 0.18124 | no | Computed successfully. |
| repeated_measures_anova | 0.997363 | 0.418211 | no | Computed successfully. |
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
