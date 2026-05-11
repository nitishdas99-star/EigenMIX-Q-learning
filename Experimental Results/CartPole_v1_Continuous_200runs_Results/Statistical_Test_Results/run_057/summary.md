# Statistical Summary: run_057.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16015e-07 | 2.06406e-06 | yes | NA | 67727.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337502 | 1 | no | 0.27708 | 67727.7 | Computed successfully. Mean diff=67727.7, median diff=0.41839. 95% bootstrap CI for mean diff: [-320.553, 203437]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.216309 | 0.865234 | no | 0.406593 | 67727.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.266846 | 1 | no | 0.384615 | 67727.7 | Wins=9, losses=4, ties=0. |
| EAC-TD3 | permutation_test | 0.526647 | 1 | no | NA | 67727.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67727.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19615e-07 | 2.06406e-06 | yes | NA | 47909.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338665 | 1 | no | 0.276387 | 47909.2 | Computed successfully. Mean diff=47909.2, median diff=-1.56743. 95% bootstrap CI for mean diff: [-407.151, 144180]. |
| TPN | wilcoxon_signed_rank | 0.541748 | 1 | no | -0.208791 | 47909.2 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 47909.2 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.845715 | 1 | no | NA | 47909.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47909.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16358e-07 | 2.06406e-06 | yes | NA | 64990 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337622 | 1 | no | 0.277008 | 64990 | Computed successfully. Mean diff=64990, median diff=0.0172417. 95% bootstrap CI for mean diff: [-333.621, 195253]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 64990 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 64990 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.533347 | 1 | no | NA | 64990 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64990 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.17847e-07 | 2.06406e-06 | yes | NA | 55298.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338297 | 1 | no | 0.276606 | 55298.4 | Computed successfully. Mean diff=55298.4, median diff=0.00811446. 95% bootstrap CI for mean diff: [-392.415, 166314]. |
| HetUp-QL | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 55298.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 55298.4 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.744826 | 1 | no | NA | 55298.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 55298.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 16.352 | 0.00258144 | yes | Computed successfully. |
| repeated_measures_anova | 0.997289 | 0.41825 | no | Computed successfully. |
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
