# Statistical Summary: run_088.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20221e-07 | 2.08088e-06 | yes | NA | 44285.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336752 | 1 | no | 0.277528 | 44285.7 | Computed successfully. Mean diff=44285.7, median diff=0.369929. 95% bootstrap CI for mean diff: [-159.521, 132896]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44285.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44285.7 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426357 | 1 | no | NA | 44285.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44285.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.26599e-07 | 2.08088e-06 | yes | NA | 29708.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337946 | 1 | no | 0.276815 | 29708.2 | Computed successfully. Mean diff=29708.2, median diff=-0.0204585. 95% bootstrap CI for mean diff: [-229.701, 89329.2]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 29708.2 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 29708.2 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.626537 | 1 | no | NA | 29708.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 29708.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20876e-07 | 2.08088e-06 | yes | NA | 42135 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336884 | 1 | no | 0.277449 | 42135 | Computed successfully. Mean diff=42135, median diff=0.00524174. 95% bootstrap CI for mean diff: [-170.182, 126468]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 42135 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 42135 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.463154 | 1 | no | NA | 42135 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42135 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27311e-07 | 2.08088e-06 | yes | NA | 30194.8 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337644 | 1 | no | 0.276995 | 30194.8 | Computed successfully. Mean diff=30194.8, median diff=-0.0231343. 95% bootstrap CI for mean diff: [-214.773, 90753.3]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 30194.8 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 30194.8 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.594741 | 1 | no | NA | 30194.8 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 30194.8 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.6 | 0.0477325 | yes | Computed successfully. |
| repeated_measures_anova | 1.00089 | 0.416377 | no | Computed successfully. |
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
