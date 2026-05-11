# Statistical Summary: run_089.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16168e-07 | 2.06467e-06 | yes | NA | 67197.9 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337486 | 1 | no | 0.27709 | 67197.9 | Computed successfully. Mean diff=67197.9, median diff=0.306443. 95% bootstrap CI for mean diff: [-317.601, 201846]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67197.9 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67197.9 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.528247 | 1 | no | NA | 67197.9 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67197.9 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.1948e-07 | 2.06467e-06 | yes | NA | 47558 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33856 | 1 | no | 0.27645 | 47558 | Computed successfully. Mean diff=47558, median diff=-1.568. 95% bootstrap CI for mean diff: [-401.445, 143105]. |
| TPN | wilcoxon_signed_rank | 0.541748 | 1 | no | -0.208791 | 47558 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 47558 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.814119 | 1 | no | NA | 47558 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47558 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16555e-07 | 2.06467e-06 | yes | NA | 64018.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.3376 | 1 | no | 0.277021 | 64018.4 | Computed successfully. Mean diff=64018.4, median diff=-0.0608421. 95% bootstrap CI for mean diff: [-329.108, 192333]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 64018.4 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 64018.4 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534447 | 1 | no | NA | 64018.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64018.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.19183e-07 | 2.06467e-06 | yes | NA | 50094.6 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338355 | 1 | no | 0.276571 | 50094.6 | Computed successfully. Mean diff=50094.6, median diff=0.0806155. 95% bootstrap CI for mean diff: [-387.474, 150689]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 50094.6 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 50094.6 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.705429 | 1 | no | NA | 50094.6 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50094.6 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 8.352 | 0.0795024 | no | Computed successfully. |
| repeated_measures_anova | 0.997507 | 0.418136 | no | Computed successfully. |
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
