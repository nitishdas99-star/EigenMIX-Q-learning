# Statistical Summary: run_164.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20222e-07 | 2.08089e-06 | yes | NA | 44236.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336755 | 1 | no | 0.277526 | 44236.8 | Computed successfully. Mean diff=44236.8, median diff=0.621167. 95% bootstrap CI for mean diff: [-159.84, 132750]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44236.8 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44236.8 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426357 | 1 | no | NA | 44236.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44236.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28078e-07 | 2.08089e-06 | yes | NA | 27691.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338013 | 1 | no | 0.276775 | 27691.7 | Computed successfully. Mean diff=27691.7, median diff=0.106759. 95% bootstrap CI for mean diff: [-228.78, 83280.3]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 27691.7 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 27691.7 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.617138 | 1 | no | NA | 27691.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27691.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20912e-07 | 2.08089e-06 | yes | NA | 41906.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33687 | 1 | no | 0.277457 | 41906.6 | Computed successfully. Mean diff=41906.6, median diff=0.0317943. 95% bootstrap CI for mean diff: [-169.36, 125781]. |
| NASH-QL | wilcoxon_signed_rank | 0.541748 | 1 | no | 0.208791 | 41906.6 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41906.6 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.463054 | 1 | no | NA | 41906.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41906.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.26914e-07 | 2.08089e-06 | yes | NA | 29847.5 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337648 | 1 | no | 0.276993 | 29847.5 | Computed successfully. Mean diff=29847.5, median diff=-0.064546. 95% bootstrap CI for mean diff: [-212.094, 89709.5]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 29847.5 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 29847.5 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.578242 | 1 | no | NA | 29847.5 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 29847.5 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.232 | 0.0240767 | yes | Computed successfully. |
| repeated_measures_anova | 1.00106 | 0.416285 | no | Computed successfully. |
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
