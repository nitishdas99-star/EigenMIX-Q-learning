# Statistical Summary: run_040.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.28358e-07 | 2.08429e-06 | yes | NA | 20900.9 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.340526 | 1 | no | 0.275282 | 20900.9 | Computed successfully. Mean diff=20900.9, median diff=-0.54. 95% bootstrap CI for mean diff: [-289.106, 63080.6]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 0.975586 | no | -0.296703 | 20900.9 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 0.581055 | no | -0.230769 | 20900.9 | Wins=5, losses=8, ties=0. |
| EAC-TD3 | permutation_test | 0.943306 | 1 | no | NA | 20900.9 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 20900.9 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28481e-07 | 2.08429e-06 | yes | NA | 20888.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.34057 | 1 | no | 0.275255 | 20888.1 | Computed successfully. Mean diff=20888.1, median diff=-0.948211. 95% bootstrap CI for mean diff: [-291.472, 63047.2]. |
| TPN | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | -0.384615 | 20888.1 | Computed successfully. |
| TPN | sign_test | 0.266846 | 0.533691 | no | -0.384615 | 20888.1 | Wins=4, losses=9, ties=0. |
| TPN | permutation_test | 0.946505 | 1 | no | NA | 20888.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 20888.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.232e-07 | 2.08429e-06 | yes | NA | 28816.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.339674 | 1 | no | 0.275787 | 28816.3 | Computed successfully. Mean diff=28816.3, median diff=-1.98181. 95% bootstrap CI for mean diff: [-305.249, 86846.5]. |
| NASH-QL | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | -0.384615 | 28816.3 | Computed successfully. |
| NASH-QL | sign_test | 0.0922852 | 0.369141 | no | -0.538462 | 28816.3 | Wins=3, losses=10, ties=0. |
| NASH-QL | permutation_test | 0.915708 | 1 | no | NA | 28816.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28816.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.21072e-07 | 2.08429e-06 | yes | NA | 35706.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.339281 | 1 | no | 0.276021 | 35706.3 | Computed successfully. Mean diff=35706.3, median diff=-1.36505. 95% bootstrap CI for mean diff: [-329.511, 107545]. |
| HetUp-QL | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | -0.384615 | 35706.3 | Computed successfully. |
| HetUp-QL | sign_test | 0.0922852 | 0.369141 | no | -0.538462 | 35706.3 | Wins=3, losses=10, ties=0. |
| HetUp-QL | permutation_test | 0.890611 | 1 | no | NA | 35706.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 35706.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 5.70711 | 0.222115 | no | Computed successfully. |
| repeated_measures_anova | 0.990038 | 0.422044 | no | Computed successfully. |
| chi_square_contingency | NA | NA | no | Skipped: negative values detected. |
| two_proportion_z_test | NA | NA | no | Skipped: denominator information not provided in metric-style CSV. |

## Data Quality

- Missing technique cells: `0`
- Non-numeric technique cells: `0`
- Rows dropped per comparison:
  - `EAC-TD3`: `0`
  - `TPN`: `0`
  - `NASH-QL`: `0`
  - `HetUp-QL`: `0`
