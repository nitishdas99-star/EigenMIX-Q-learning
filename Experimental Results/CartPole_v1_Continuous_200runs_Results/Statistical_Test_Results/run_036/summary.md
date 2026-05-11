# Statistical Summary: run_036.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16058e-07 | 2.06423e-06 | yes | NA | 67614.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337494 | 1 | no | 0.277085 | 67614.5 | Computed successfully. Mean diff=67614.5, median diff=0.458783. 95% bootstrap CI for mean diff: [-319.714, 203096]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 67614.5 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67614.5 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.523948 | 1 | no | NA | 67614.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67614.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19062e-07 | 2.06423e-06 | yes | NA | 49529.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.3384 | 1 | no | 0.276545 | 49529.3 | Computed successfully. Mean diff=49529.3, median diff=0.0721876. 95% bootstrap CI for mean diff: [-392.569, 148997]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 49529.3 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 49529.3 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.724428 | 1 | no | NA | 49529.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 49529.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16262e-07 | 2.06423e-06 | yes | NA | 65525.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337596 | 1 | no | 0.277023 | 65525.5 | Computed successfully. Mean diff=65525.5, median diff=0.00968612. 95% bootstrap CI for mean diff: [-331.231, 196854]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 65525.5 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 65525.5 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.534047 | 1 | no | NA | 65525.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65525.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18871e-07 | 2.06423e-06 | yes | NA | 50852 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338337 | 1 | no | 0.276582 | 50852 | Computed successfully. Mean diff=50852, median diff=0.0451896. 95% bootstrap CI for mean diff: [-387.438, 152961]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 50852 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 50852 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.69773 | 1 | no | NA | 50852 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50852 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.2769 | 0.0360126 | yes | Computed successfully. |
| repeated_measures_anova | 0.997465 | 0.418158 | no | Computed successfully. |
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
