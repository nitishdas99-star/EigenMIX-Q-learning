# Statistical Summary: run_102.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20134e-07 | 2.08053e-06 | yes | NA | 44395.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336772 | 1 | no | 0.277516 | 44395.4 | Computed successfully. Mean diff=44395.4, median diff=0.286233. 95% bootstrap CI for mean diff: [-161.199, 133228]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44395.4 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44395.4 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422458 | 1 | no | NA | 44395.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44395.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.2905e-07 | 2.08053e-06 | yes | NA | 27502.8 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337935 | 1 | no | 0.276822 | 27502.8 | Computed successfully. Mean diff=27502.8, median diff=-0.0152342. 95% bootstrap CI for mean diff: [-225.919, 82704.6]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 27502.8 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 27502.8 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.608339 | 1 | no | NA | 27502.8 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27502.8 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21138e-07 | 2.08053e-06 | yes | NA | 41409.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336872 | 1 | no | 0.277456 | 41409.4 | Computed successfully. Mean diff=41409.4, median diff=0.0180566. 95% bootstrap CI for mean diff: [-170.58, 124290]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 41409.4 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41409.4 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.462954 | 1 | no | NA | 41409.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41409.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.29523e-07 | 2.08053e-06 | yes | NA | 27273.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337675 | 1 | no | 0.276976 | 27273.3 | Computed successfully. Mean diff=27273.3, median diff=0.112215. 95% bootstrap CI for mean diff: [-212.229, 81984.8]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 27273.3 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 27273.3 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.577842 | 1 | no | NA | 27273.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 27273.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.08 | 0.0391014 | yes | Computed successfully. |
| repeated_measures_anova | 1.00114 | 0.416248 | no | Computed successfully. |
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
