# Statistical Summary: run_059.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16051e-07 | 2.0642e-06 | yes | NA | 67801.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337483 | 1 | no | 0.277091 | 67801.6 | Computed successfully. Mean diff=67801.6, median diff=0.334805. 95% bootstrap CI for mean diff: [-317.857, 203657]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 67801.6 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 67801.6 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.528547 | 1 | no | NA | 67801.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67801.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18475e-07 | 2.0642e-06 | yes | NA | 52264.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338386 | 1 | no | 0.276553 | 52264.1 | Computed successfully. Mean diff=52264.1, median diff=-0.0118326. 95% bootstrap CI for mean diff: [-393.48, 157214]. |
| TPN | wilcoxon_signed_rank | 1 | 1 | no | 0.010989 | 52264.1 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 52264.1 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.763924 | 1 | no | NA | 52264.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 52264.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16258e-07 | 2.0642e-06 | yes | NA | 65692.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337581 | 1 | no | 0.277033 | 65692.6 | Computed successfully. Mean diff=65692.6, median diff=-0.00899907. 95% bootstrap CI for mean diff: [-328.214, 197353]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 65692.6 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 65692.6 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534347 | 1 | no | NA | 65692.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65692.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18324e-07 | 2.0642e-06 | yes | NA | 53931.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33828 | 1 | no | 0.276616 | 53931.4 | Computed successfully. Mean diff=53931.4, median diff=0.0636715. 95% bootstrap CI for mean diff: [-386.457, 162203]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 53931.4 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 53931.4 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.719028 | 1 | no | NA | 53931.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 53931.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 8.86154 | 0.0646551 | no | Computed successfully. |
| repeated_measures_anova | 0.99732 | 0.418234 | no | Computed successfully. |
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
