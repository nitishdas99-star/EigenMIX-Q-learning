# Statistical Summary: run_011.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20221e-07 | 2.08088e-06 | yes | NA | 44233.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336762 | 1 | no | 0.277521 | 44233.4 | Computed successfully. Mean diff=44233.4, median diff=0.630227. 95% bootstrap CI for mean diff: [-160.631, 132740]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44233.4 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44233.4 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.422858 | 1 | no | NA | 44233.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44233.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.30062e-07 | 2.08088e-06 | yes | NA | 28031 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338237 | 1 | no | 0.276641 | 28031 | Computed successfully. Mean diff=28031, median diff=-0.067443. 95% bootstrap CI for mean diff: [-261.913, 84337.2]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 28031 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 28031 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.610839 | 1 | no | NA | 28031 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 28031 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.24589e-07 | 2.08088e-06 | yes | NA | 41461.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337284 | 1 | no | 0.27721 | 41461.4 | Computed successfully. Mean diff=41461.4, median diff=0.129768. 95% bootstrap CI for mean diff: [-254.138, 124545]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 41461.4 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41461.4 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.532547 | 1 | no | NA | 41461.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41461.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.31484e-07 | 2.08088e-06 | yes | NA | 31159.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338295 | 1 | no | 0.276607 | 31159.4 | Computed successfully. Mean diff=31159.4, median diff=0.0782506. 95% bootstrap CI for mean diff: [-318.642, 93766.4]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 31159.4 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 31159.4 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.585841 | 1 | no | NA | 31159.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31159.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.66154 | 0.0465318 | yes | Computed successfully. |
| repeated_measures_anova | 1.00006 | 0.41681 | no | Computed successfully. |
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
