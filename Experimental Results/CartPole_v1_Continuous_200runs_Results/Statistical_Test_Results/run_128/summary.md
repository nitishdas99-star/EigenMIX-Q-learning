# Statistical Summary: run_128.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20117e-07 | 2.08047e-06 | yes | NA | 44649.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.33675 | 1 | no | 0.277529 | 44649.7 | Computed successfully. Mean diff=44649.7, median diff=0.355091. 95% bootstrap CI for mean diff: [-159.241, 133987]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44649.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44649.7 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426657 | 1 | no | NA | 44649.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44649.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.33788e-07 | 2.08047e-06 | yes | NA | 24821.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338461 | 1 | no | 0.276508 | 24821.7 | Computed successfully. Mean diff=24821.7, median diff=0.0156682. 95% bootstrap CI for mean diff: [-270.738, 74719.1]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 24821.7 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 24821.7 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.626137 | 1 | no | NA | 24821.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 24821.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.25285e-07 | 2.08047e-06 | yes | NA | 41412.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337338 | 1 | no | 0.277177 | 41412.5 | Computed successfully. Mean diff=41412.5, median diff=-0.0128276. 95% bootstrap CI for mean diff: [-269.636, 124413]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 41412.5 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41412.5 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534447 | 1 | no | NA | 41412.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41412.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.3331e-07 | 2.08047e-06 | yes | NA | 28804.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338257 | 1 | no | 0.27663 | 28804.4 | Computed successfully. Mean diff=28804.4, median diff=-0.0592699. 95% bootstrap CI for mean diff: [-296.444, 86679.6]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 28804.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 28804.4 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.59534 | 1 | no | NA | 28804.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28804.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.2 | 0.0244059 | yes | Computed successfully. |
| repeated_measures_anova | 1.00047 | 0.416592 | no | Computed successfully. |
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
