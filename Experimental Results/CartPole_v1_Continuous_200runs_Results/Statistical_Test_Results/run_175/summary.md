# Statistical Summary: run_175.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16068e-07 | 2.06181e-06 | yes | NA | 67840.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337482 | 1 | no | 0.277092 | 67840.7 | Computed successfully. Mean diff=67840.7, median diff=0.314626. 95% bootstrap CI for mean diff: [-318.616, 203773]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 67840.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67840.7 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.521248 | 1 | no | NA | 67840.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67840.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.15762e-07 | 2.06181e-06 | yes | NA | 54754.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338037 | 1 | no | 0.276761 | 54754.6 | Computed successfully. Mean diff=54754.6, median diff=0.103481. 95% bootstrap CI for mean diff: [-308.219, 164595]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 54754.6 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 54754.6 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.731327 | 1 | no | NA | 54754.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54754.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.15452e-07 | 2.06181e-06 | yes | NA | 65729.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337489 | 1 | no | 0.277087 | 65729.7 | Computed successfully. Mean diff=65729.7, median diff=0.0795091. 95% bootstrap CI for mean diff: [-292.127, 197428]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 65729.7 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 65729.7 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.532547 | 1 | no | NA | 65729.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65729.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.15957e-07 | 2.06181e-06 | yes | NA | 56449.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.3379 | 1 | no | 0.276842 | 56449.2 | Computed successfully. Mean diff=56449.2, median diff=-0.0244634. 95% bootstrap CI for mean diff: [-304.813, 169657]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 56449.2 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 56449.2 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.644836 | 1 | no | NA | 56449.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56449.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 6.33846 | 0.175257 | no | Computed successfully. |
| repeated_measures_anova | 0.99764 | 0.418067 | no | Computed successfully. |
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
