# Statistical Summary: run_140.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16162e-07 | 2.06465e-06 | yes | NA | 67198.1 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337484 | 1 | no | 0.27709 | 67198.1 | Computed successfully. Mean diff=67198.1, median diff=0.452666. 95% bootstrap CI for mean diff: [-317.466, 201846]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 67198.1 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67198.1 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.528447 | 1 | no | NA | 67198.1 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67198.1 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.19551e-07 | 2.06465e-06 | yes | NA | 47556.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338576 | 1 | no | 0.27644 | 47556.5 | Computed successfully. Mean diff=47556.5, median diff=-1.568. 95% bootstrap CI for mean diff: [-401.964, 143103]. |
| TPN | wilcoxon_signed_rank | 0.454834 | 1 | no | -0.252747 | 47556.5 | Computed successfully. |
| TPN | sign_test | 0.266846 | 1 | no | -0.384615 | 47556.5 | Wins=4, losses=9, ties=0. |
| TPN | permutation_test | 0.814819 | 1 | no | NA | 47556.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 47556.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.1646e-07 | 2.06465e-06 | yes | NA | 64732.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337602 | 1 | no | 0.27702 | 64732.7 | Computed successfully. Mean diff=64732.7, median diff=0.0366513. 95% bootstrap CI for mean diff: [-330.117, 194478]. |
| NASH-QL | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 64732.7 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 64732.7 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.531647 | 1 | no | NA | 64732.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64732.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.1906e-07 | 2.06465e-06 | yes | NA | 50097 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338331 | 1 | no | 0.276586 | 50097 | Computed successfully. Mean diff=50097, median diff=0.118875. 95% bootstrap CI for mean diff: [-386.55, 150690]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 50097 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 50097 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.663834 | 1 | no | NA | 50097 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 50097 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 18.272 | 0.00109182 | yes | Computed successfully. |
| repeated_measures_anova | 0.997529 | 0.418125 | no | Computed successfully. |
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
