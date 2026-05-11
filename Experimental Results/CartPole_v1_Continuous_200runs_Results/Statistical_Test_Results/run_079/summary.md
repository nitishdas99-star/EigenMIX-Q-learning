# Statistical Summary: run_079.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16165e-07 | 2.06466e-06 | yes | NA | 67198.1 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337484 | 1 | no | 0.27709 | 67198.1 | Computed successfully. Mean diff=67198.1, median diff=0.70617. 95% bootstrap CI for mean diff: [-317.44, 201846]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.216309 | 0.763672 | no | 0.406593 | 67198.1 | Computed successfully. |
| EAC-TD3 | sign_test | 0.266846 | 1 | no | 0.384615 | 67198.1 | Wins=9, losses=4, ties=0. |
| EAC-TD3 | permutation_test | 0.526647 | 1 | no | NA | 67198.1 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67198.1 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19512e-07 | 2.06466e-06 | yes | NA | 47556.9 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338572 | 1 | no | 0.276442 | 47556.9 | Computed successfully. Mean diff=47556.9, median diff=-1.568. 95% bootstrap CI for mean diff: [-401.008, 143103]. |
| TPN | wilcoxon_signed_rank | 0.587891 | 1 | no | -0.186813 | 47556.9 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 47556.9 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.813819 | 1 | no | NA | 47556.9 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47556.9 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16569e-07 | 2.06466e-06 | yes | NA | 64018.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337601 | 1 | no | 0.277021 | 64018.3 | Computed successfully. Mean diff=64018.3, median diff=0.166448. 95% bootstrap CI for mean diff: [-329.779, 192332]. |
| NASH-QL | wilcoxon_signed_rank | 0.190918 | 0.763672 | no | 0.428571 | 64018.3 | Computed successfully. |
| NASH-QL | sign_test | 0.266846 | 1 | no | 0.384615 | 64018.3 | Wins=9, losses=4, ties=0. |
| NASH-QL | permutation_test | 0.527447 | 1 | no | NA | 64018.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64018.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1942e-07 | 2.06466e-06 | yes | NA | 50089.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338407 | 1 | no | 0.27654 | 50089.4 | Computed successfully. Mean diff=50089.4, median diff=0.117604. 95% bootstrap CI for mean diff: [-389.191, 150684]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 50089.4 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 50089.4 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.744126 | 1 | no | NA | 50089.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50089.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 14.176 | 0.00675401 | yes | Computed successfully. |
| repeated_measures_anova | 0.99749 | 0.418145 | no | Computed successfully. |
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
