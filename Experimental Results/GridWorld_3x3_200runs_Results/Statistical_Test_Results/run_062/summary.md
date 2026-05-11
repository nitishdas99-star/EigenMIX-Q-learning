# Statistical Summary: run_062.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 4.08011e-06 | 8.50577e-06 | yes | NA | 184.957 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.504921 | 1 | no | 0.190641 | 184.957 | Computed successfully. Mean diff=184.957, median diff=-0.438363. 95% bootstrap CI for mean diff: [-190.57, 760.699]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.0803223 | 0.321289 | no | -0.56044 | 184.957 | Computed successfully. |
| EAC-TD3 | sign_test | 0.0922852 | 0.18457 | no | -0.538462 | 184.957 | Wins=3, losses=10, ties=0. |
| EAC-TD3 | permutation_test | 0.991801 | 1 | no | NA | 184.957 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 184.957 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 2.12644e-06 | 8.50577e-06 | yes | NA | 312.102 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.445114 | 1 | no | 0.218981 | 312.102 | Computed successfully. Mean diff=312.102, median diff=-0.432749. 95% bootstrap CI for mean diff: [-193.68, 1145.37]. |
| TPN | wilcoxon_signed_rank | 0.0803223 | 0.321289 | no | -0.56044 | 312.102 | Computed successfully. |
| TPN | sign_test | 0.0224609 | 0.0898438 | no | -0.692308 | 312.102 | Wins=2, losses=11, ties=0. |
| TPN | permutation_test | 0.983802 | 1 | no | NA | 312.102 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 312.102 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 2.54914e-06 | 8.50577e-06 | yes | NA | 331.334 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.461164 | 1 | no | 0.211153 | 331.334 | Computed successfully. Mean diff=331.334, median diff=-2.95969. 95% bootstrap CI for mean diff: [-230.468, 1251.02]. |
| NASH-QL | wilcoxon_signed_rank | 0.0803223 | 0.321289 | no | -0.56044 | 331.334 | Computed successfully. |
| NASH-QL | sign_test | 0.0224609 | 0.0898438 | no | -0.692308 | 331.334 | Wins=2, losses=11, ties=0. |
| NASH-QL | permutation_test | 0.987401 | 1 | no | NA | 331.334 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 331.334 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 4.25055e-06 | 8.50577e-06 | yes | NA | 185.304 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.509037 | 1 | no | 0.188768 | 185.304 | Computed successfully. Mean diff=185.304, median diff=-1.19606. 95% bootstrap CI for mean diff: [-192.682, 767.744]. |
| HetUp-QL | wilcoxon_signed_rank | 0.0803223 | 0.321289 | no | -0.56044 | 185.304 | Computed successfully. |
| HetUp-QL | sign_test | 0.0922852 | 0.18457 | no | -0.538462 | 185.304 | Wins=3, losses=10, ties=0. |
| HetUp-QL | permutation_test | 0.991801 | 1 | no | NA | 185.304 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 185.304 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.004 | 0.0265189 | yes | Computed successfully. |
| repeated_measures_anova | 0.604392 | 0.661346 | no | Computed successfully. |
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
