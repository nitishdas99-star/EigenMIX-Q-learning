# Statistical Summary: run_013.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20154e-07 | 2.08062e-06 | yes | NA | 44583 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336741 | 1 | no | 0.277534 | 44583 | Computed successfully. Mean diff=44583, median diff=0.422746. 95% bootstrap CI for mean diff: [-158.03, 133785]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44583 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44583 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.422858 | 1 | no | NA | 44583 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44583 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28977e-07 | 2.08062e-06 | yes | NA | 28644.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338022 | 1 | no | 0.27677 | 28644.5 | Computed successfully. Mean diff=28644.5, median diff=0.0823438. 95% bootstrap CI for mean diff: [-244.605, 86150.8]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 28644.5 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 28644.5 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.607539 | 1 | no | NA | 28644.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 28644.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.23567e-07 | 2.08062e-06 | yes | NA | 41248.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337117 | 1 | no | 0.27731 | 41248.3 | Computed successfully. Mean diff=41248.3, median diff=-0.0345556. 95% bootstrap CI for mean diff: [-222.333, 123868]. |
| NASH-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 41248.3 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 41248.3 | Wins=5, losses=8, ties=0. |
| NASH-QL | permutation_test | 0.534747 | 1 | no | NA | 41248.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41248.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27205e-07 | 2.08062e-06 | yes | NA | 31826.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33779 | 1 | no | 0.276908 | 31826.1 | Computed successfully. Mean diff=31826.1, median diff=0.0890297. 95% bootstrap CI for mean diff: [-243.815, 95681.3]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 31826.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 31826.1 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.574643 | 1 | no | NA | 31826.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31826.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 8.24615 | 0.0829662 | no | Computed successfully. |
| repeated_measures_anova | 1.00046 | 0.416601 | no | Computed successfully. |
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
