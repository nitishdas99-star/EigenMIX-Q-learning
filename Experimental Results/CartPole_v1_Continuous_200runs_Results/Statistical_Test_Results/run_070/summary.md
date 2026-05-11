# Statistical Summary: run_070.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16047e-07 | 2.06419e-06 | yes | NA | 67832.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337485 | 1 | no | 0.27709 | 67832.7 | Computed successfully. Mean diff=67832.7, median diff=0.658937. 95% bootstrap CI for mean diff: [-318.455, 203750]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67832.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67832.7 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.524648 | 1 | no | NA | 67832.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67832.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19169e-07 | 2.06419e-06 | yes | NA | 50129.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338461 | 1 | no | 0.276508 | 50129.2 | Computed successfully. Mean diff=50129.2, median diff=0.0395103. 95% bootstrap CI for mean diff: [-394.768, 150813]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 50129.2 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 50129.2 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.766523 | 1 | no | NA | 50129.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 50129.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16467e-07 | 2.06419e-06 | yes | NA | 64622.2 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337607 | 1 | no | 0.277017 | 64622.2 | Computed successfully. Mean diff=64622.2, median diff=0.108251. 95% bootstrap CI for mean diff: [-330.173, 194146]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 64622.2 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 64622.2 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.532247 | 1 | no | NA | 64622.2 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64622.2 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1862e-07 | 2.06419e-06 | yes | NA | 53130.6 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338314 | 1 | no | 0.276596 | 53130.6 | Computed successfully. Mean diff=53130.6, median diff=0.221979. 95% bootstrap CI for mean diff: [-386.326, 159802]. |
| HetUp-QL | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 53130.6 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 53130.6 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.728527 | 1 | no | NA | 53130.6 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 53130.6 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.7645 | 0.0293424 | yes | Computed successfully. |
| repeated_measures_anova | 0.997337 | 0.418225 | no | Computed successfully. |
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
