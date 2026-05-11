# Statistical Summary: run_098.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16049e-07 | 2.06419e-06 | yes | NA | 67840.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337482 | 1 | no | 0.277092 | 67840.7 | Computed successfully. Mean diff=67840.7, median diff=0.426045. 95% bootstrap CI for mean diff: [-317.927, 203774]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 67840.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67840.7 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.521448 | 1 | no | NA | 67840.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67840.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.17625e-07 | 2.06419e-06 | yes | NA | 54727 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338291 | 1 | no | 0.276609 | 54727 | Computed successfully. Mean diff=54727, median diff=0.0149005. 95% bootstrap CI for mean diff: [-392.415, 164594]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 54727 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 54727 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.723728 | 1 | no | NA | 54727 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54727 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16339e-07 | 2.06419e-06 | yes | NA | 65717.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337584 | 1 | no | 0.277031 | 65717.4 | Computed successfully. Mean diff=65717.4, median diff=0.0403086. 95% bootstrap CI for mean diff: [-329.097, 197428]. |
| NASH-QL | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 65717.4 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 65717.4 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.531947 | 1 | no | NA | 65717.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65717.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17656e-07 | 2.06419e-06 | yes | NA | 56412.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33823 | 1 | no | 0.276646 | 56412.2 | Computed successfully. Mean diff=56412.2, median diff=-0.237678. 95% bootstrap CI for mean diff: [-387.866, 169646]. |
| HetUp-QL | wilcoxon_signed_rank | 1 | 1 | no | -0.010989 | 56412.2 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 56412.2 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.730027 | 1 | no | NA | 56412.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56412.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.2308 | 0.0102016 | yes | Computed successfully. |
| repeated_measures_anova | 0.997193 | 0.4183 | no | Computed successfully. |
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
