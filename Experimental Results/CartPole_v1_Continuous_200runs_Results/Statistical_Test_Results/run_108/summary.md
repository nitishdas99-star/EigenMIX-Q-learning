# Statistical Summary: run_108.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.2015e-07 | 2.0806e-06 | yes | NA | 44546.1 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336744 | 1 | no | 0.277532 | 44546.1 | Computed successfully. Mean diff=44546.1, median diff=0.462391. 95% bootstrap CI for mean diff: [-158.376, 133675]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44546.1 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44546.1 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.422358 | 1 | no | NA | 44546.1 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44546.1 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.31534e-07 | 2.0806e-06 | yes | NA | 28570.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33822 | 1 | no | 0.276652 | 28570.7 | Computed successfully. Mean diff=28570.7, median diff=0.077248. 95% bootstrap CI for mean diff: [-287.282, 85968.7]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 28570.7 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 28570.7 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.577942 | 1 | no | NA | 28570.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 28570.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.24021e-07 | 2.0806e-06 | yes | NA | 42513.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337233 | 1 | no | 0.27724 | 42513.3 | Computed successfully. Mean diff=42513.3, median diff=-0.0432053. 95% bootstrap CI for mean diff: [-249.542, 127691]. |
| NASH-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 42513.3 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 42513.3 | Wins=5, losses=8, ties=0. |
| NASH-QL | permutation_test | 0.534747 | 1 | no | NA | 42513.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42513.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.29931e-07 | 2.0806e-06 | yes | NA | 32115 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338053 | 1 | no | 0.276752 | 32115 | Computed successfully. Mean diff=32115, median diff=-0.0858253. 95% bootstrap CI for mean diff: [-296.134, 96602.1]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 32115 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 32115 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.579142 | 1 | no | NA | 32115 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32115 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.0462 | 0.0110525 | yes | Computed successfully. |
| repeated_measures_anova | 1.00017 | 0.416751 | no | Computed successfully. |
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
