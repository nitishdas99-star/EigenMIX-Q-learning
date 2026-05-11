# Statistical Summary: run_152.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20152e-07 | 2.08061e-06 | yes | NA | 44566 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336744 | 1 | no | 0.277532 | 44566 | Computed successfully. Mean diff=44566, median diff=0.34495. 95% bootstrap CI for mean diff: [-158.263, 133735]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44566 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44566 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.424858 | 1 | no | NA | 44566 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44566 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.2477e-07 | 2.08061e-06 | yes | NA | 30936.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337968 | 1 | no | 0.276802 | 30936.6 | Computed successfully. Mean diff=30936.6, median diff=-0.0194882. 95% bootstrap CI for mean diff: [-229.192, 93022]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 30936.6 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 30936.6 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.627037 | 1 | no | NA | 30936.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30936.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20799e-07 | 2.08061e-06 | yes | NA | 42223.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336858 | 1 | no | 0.277464 | 42223.5 | Computed successfully. Mean diff=42223.5, median diff=0.0420438. 95% bootstrap CI for mean diff: [-168.699, 126729]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 42223.5 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 42223.5 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.445755 | 1 | no | NA | 42223.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42223.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25006e-07 | 2.08061e-06 | yes | NA | 32610.6 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337602 | 1 | no | 0.27702 | 32610.6 | Computed successfully. Mean diff=32610.6, median diff=0.148792. 95% bootstrap CI for mean diff: [-212.124, 98001]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 32610.6 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 32610.6 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.573043 | 1 | no | NA | 32610.6 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32610.6 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.384 | 0.0147129 | yes | Computed successfully. |
| repeated_measures_anova | 1.00076 | 0.416445 | no | Computed successfully. |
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
