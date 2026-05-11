# Statistical Summary: run_055.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16036e-07 | 2.05691e-06 | yes | NA | 67839.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337492 | 1 | no | 0.277086 | 67839.3 | Computed successfully. Mean diff=67839.3, median diff=0.338204. 95% bootstrap CI for mean diff: [-319.903, 203771]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 67839.3 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67839.3 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.519948 | 1 | no | NA | 67839.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67839.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.15996e-07 | 2.05691e-06 | yes | NA | 54740.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338168 | 1 | no | 0.276682 | 54740.3 | Computed successfully. Mean diff=54740.3, median diff=0.0745531. 95% bootstrap CI for mean diff: [-332.797, 164586]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 54740.3 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 54740.3 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.784922 | 1 | no | NA | 54740.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 54740.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.14228e-07 | 2.05691e-06 | yes | NA | 65747.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337353 | 1 | no | 0.277169 | 65747.5 | Computed successfully. Mean diff=65747.5, median diff=0.0909009. 95% bootstrap CI for mean diff: [-237.867, 197426]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 65747.5 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 65747.5 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.532347 | 1 | no | NA | 65747.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 65747.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.15778e-07 | 2.05691e-06 | yes | NA | 56445.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337934 | 1 | no | 0.276822 | 56445.4 | Computed successfully. Mean diff=56445.4, median diff=0.0630935. 95% bootstrap CI for mean diff: [-300.703, 169651]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 56445.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 56445.4 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.685531 | 1 | no | NA | 56445.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 56445.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.5077 | 0.0214135 | yes | Computed successfully. |
| repeated_measures_anova | 0.997751 | 0.418009 | no | Computed successfully. |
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
