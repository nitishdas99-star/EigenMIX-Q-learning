# Statistical Summary: run_162.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 8.20622e-07 | 2.21044e-06 | yes | NA | -5071.04 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.331452 | 1 | no | -0.280713 | -5071.04 | Computed successfully. Mean diff=-5071.04, median diff=-0.234295. 95% bootstrap CI for mean diff: [-15243.9, 257.669]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 0.375732 | no | -0.296703 | -5071.04 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 0.581055 | no | -0.230769 | -5071.04 | Wins=5, losses=8, ties=0. |
| EAC-TD3 | permutation_test | 0.422058 | 0.756124 | no | NA | -5071.04 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | -5071.04 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.8546e-07 | 2.21044e-06 | yes | NA | -9910.07 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33663 | 1 | no | -0.2776 | -9910.07 | Computed successfully. Mean diff=-9910.07, median diff=-11.7948. 95% bootstrap CI for mean diff: [-29813, 189.362]. |
| TPN | wilcoxon_signed_rank | 0.0170898 | 0.0512695 | no | -0.736264 | -9910.07 | Computed successfully. |
| TPN | sign_test | 0.00341797 | 0.0102539 | yes | -0.846154 | -9910.07 | Wins=1, losses=12, ties=0. |
| TPN | permutation_test | 0.378062 | 0.756124 | no | NA | -9910.07 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | -9910.07 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 6.06781e-07 | 2.21044e-06 | yes | NA | -5324.74 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.327553 | 1 | no | -0.283079 | -5324.74 | Computed successfully. Mean diff=-5324.74, median diff=-0.556542. 95% bootstrap CI for mean diff: [-15839.1, 22.8991]. |
| NASH-QL | wilcoxon_signed_rank | 0.167725 | 0.335449 | no | -0.450549 | -5324.74 | Computed successfully. |
| NASH-QL | sign_test | 0.0922852 | 0.18457 | no | -0.538462 | -5324.74 | Wins=3, losses=10, ties=0. |
| NASH-QL | permutation_test | 0.19838 | 0.59514 | no | NA | -5324.74 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | -5324.74 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.5261e-07 | 2.21044e-06 | yes | NA | -9918.04 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.328675 | 1 | no | -0.282396 | -9918.04 | Computed successfully. Mean diff=-9918.04, median diff=-36.136. 95% bootstrap CI for mean diff: [-29475.6, -27.6536]. |
| HetUp-QL | wilcoxon_signed_rank | 0.000244141 | 0.000976562 | yes | -1 | -9918.04 | Computed successfully. |
| HetUp-QL | sign_test | 0.000244141 | 0.000976562 | yes | -1 | -9918.04 | Wins=0, losses=13, ties=0. |
| HetUp-QL | permutation_test | 0.00019998 | 0.00079992 | yes | NA | -9918.04 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | -9918.04 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 17.792 | 0.00135511 | yes | Computed successfully. |
| repeated_measures_anova | 1.01655 | 0.408303 | no | Computed successfully. |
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
