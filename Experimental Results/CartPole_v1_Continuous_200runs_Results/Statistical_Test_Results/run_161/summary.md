# Statistical Summary: run_161.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20254e-07 | 2.08102e-06 | yes | NA | 44221.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336745 | 1 | no | 0.277532 | 44221.4 | Computed successfully. Mean diff=44221.4, median diff=0.42034. 95% bootstrap CI for mean diff: [-158.52, 132701]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44221.4 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44221.4 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.422658 | 1 | no | NA | 44221.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44221.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.30043e-07 | 2.08102e-06 | yes | NA | 25339.8 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33814 | 1 | no | 0.276699 | 25339.8 | Computed successfully. Mean diff=25339.8, median diff=0.0193165. 95% bootstrap CI for mean diff: [-229.828, 76228.6]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 25339.8 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 25339.8 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.625637 | 1 | no | NA | 25339.8 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 25339.8 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21133e-07 | 2.08102e-06 | yes | NA | 41342.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33686 | 1 | no | 0.277463 | 41342.4 | Computed successfully. Mean diff=41342.4, median diff=-0.130462. 95% bootstrap CI for mean diff: [-168.684, 124088]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 41342.4 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41342.4 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.455454 | 1 | no | NA | 41342.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41342.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.24993e-07 | 2.08102e-06 | yes | NA | 32411.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337647 | 1 | no | 0.276993 | 32411.7 | Computed successfully. Mean diff=32411.7, median diff=-0.0975219. 95% bootstrap CI for mean diff: [-214.24, 97409.1]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 32411.7 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 32411.7 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.586741 | 1 | no | NA | 32411.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32411.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 7.36 | 0.118044 | no | Computed successfully. |
| repeated_measures_anova | 1.00112 | 0.416255 | no | Computed successfully. |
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
