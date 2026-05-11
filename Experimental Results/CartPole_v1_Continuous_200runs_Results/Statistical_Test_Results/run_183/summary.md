# Statistical Summary: run_183.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20174e-07 | 2.08069e-06 | yes | NA | 44443.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336757 | 1 | no | 0.277525 | 44443.5 | Computed successfully. Mean diff=44443.5, median diff=0.457543. 95% bootstrap CI for mean diff: [-159.881, 133370]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44443.5 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44443.5 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.429357 | 1 | no | NA | 44443.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44443.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.30097e-07 | 2.08069e-06 | yes | NA | 25853.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337824 | 1 | no | 0.276888 | 25853.5 | Computed successfully. Mean diff=25853.5, median diff=-0.0814707. 95% bootstrap CI for mean diff: [-215.03, 77737.3]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 25853.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 25853.5 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.586141 | 1 | no | NA | 25853.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 25853.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21252e-07 | 2.08069e-06 | yes | NA | 41255.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33685 | 1 | no | 0.277469 | 41255.7 | Computed successfully. Mean diff=41255.7, median diff=0.141439. 95% bootstrap CI for mean diff: [-168.637, 123825]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 41255.7 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41255.7 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.447355 | 1 | no | NA | 41255.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41255.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.2855e-07 | 2.08069e-06 | yes | NA | 28482.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337622 | 1 | no | 0.277008 | 28482.2 | Computed successfully. Mean diff=28482.2, median diff=0.0609191. 95% bootstrap CI for mean diff: [-211.073, 85608.8]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 28482.2 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 28482.2 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.577842 | 1 | no | NA | 28482.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28482.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.288 | 0.0153333 | yes | Computed successfully. |
| repeated_measures_anova | 1.00124 | 0.416192 | no | Computed successfully. |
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
