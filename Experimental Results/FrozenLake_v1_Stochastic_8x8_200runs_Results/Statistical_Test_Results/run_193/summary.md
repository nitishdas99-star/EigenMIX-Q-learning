# Statistical Summary: run_193.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 2.96662e-05 | 0.000108046 | yes | NA | -71.1416 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.701102 | 1 | no | -0.109041 | -71.1416 | Computed successfully. Mean diff=-71.1416, median diff=3.048e-07. 95% bootstrap CI for mean diff: [-461.907, 245.118]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.839355 | 1 | no | -0.0769231 | -71.1416 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | -71.1416 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.708029 | 1 | no | NA | -71.1416 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | -71.1416 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 3.02291e-05 | 0.000108046 | yes | NA | -71.7558 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.698618 | 1 | no | -0.11 | -71.7558 | Computed successfully. Mean diff=-71.7558, median diff=-3.10691e-05. 95% bootstrap CI for mean diff: [-462.514, 243.907]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | -0.164835 | -71.7558 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | -71.7558 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.706829 | 1 | no | NA | -71.7558 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | -71.7558 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 2.70114e-05 | 0.000108046 | yes | NA | -69.5268 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.707537 | 1 | no | -0.106564 | -69.5268 | Computed successfully. Mean diff=-69.5268, median diff=-8.22e-07. 95% bootstrap CI for mean diff: [-460.305, 246.89]. |
| NASH-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | -0.120879 | -69.5268 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | -69.5268 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.766523 | 1 | no | NA | -69.5268 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | -69.5268 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 3.04935e-05 | 0.000108046 | yes | NA | -71.8232 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.698355 | 1 | no | -0.110101 | -71.8232 | Computed successfully. Mean diff=-71.8232, median diff=-2.5091e-06. 95% bootstrap CI for mean diff: [-462.57, 244.062]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | -0.164835 | -71.8232 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | -0.230769 | -71.8232 | Wins=5, losses=8, ties=0. |
| HetUp-QL | permutation_test | 0.706829 | 1 | no | NA | -71.8232 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | -71.8232 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 2.67299 | 0.61395 | no | Computed successfully. |
| repeated_measures_anova | 0.154362 | 0.960114 | no | Computed successfully. |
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
