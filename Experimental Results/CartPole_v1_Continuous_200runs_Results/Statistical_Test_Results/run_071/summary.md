# Statistical Summary: run_071.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.2007e-07 | 2.08028e-06 | yes | NA | 44708.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336763 | 1 | no | 0.277521 | 44708.3 | Computed successfully. Mean diff=44708.3, median diff=0.36894. 95% bootstrap CI for mean diff: [-160.344, 134165]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44708.3 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44708.3 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426457 | 1 | no | NA | 44708.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44708.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.32864e-07 | 2.08028e-06 | yes | NA | 26507.9 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338331 | 1 | no | 0.276586 | 26507.9 | Computed successfully. Mean diff=26507.9, median diff=-0.0141016. 95% bootstrap CI for mean diff: [-275.3, 79776.2]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 26507.9 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 26507.9 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.60304 | 1 | no | NA | 26507.9 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 26507.9 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.22513e-07 | 2.08028e-06 | yes | NA | 42372 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337084 | 1 | no | 0.277329 | 42372 | Computed successfully. Mean diff=42372, median diff=-0.016354. 95% bootstrap CI for mean diff: [-213.456, 127229]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 42372 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 42372 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.518448 | 1 | no | NA | 42372 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42372 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.28072e-07 | 2.08028e-06 | yes | NA | 30816.9 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337798 | 1 | no | 0.276903 | 30816.9 | Computed successfully. Mean diff=30816.9, median diff=0.00503906. 95% bootstrap CI for mean diff: [-236.899, 92648.8]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 30816.9 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 30816.9 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.594241 | 1 | no | NA | 30816.9 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 30816.9 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.5385 | 0.00892357 | yes | Computed successfully. |
| repeated_measures_anova | 1.00073 | 0.416459 | no | Computed successfully. |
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
