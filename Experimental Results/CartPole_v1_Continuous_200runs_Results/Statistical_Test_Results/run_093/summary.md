# Statistical Summary: run_093.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20055e-07 | 2.08022e-06 | yes | NA | 44780 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.33675 | 1 | no | 0.277529 | 44780 | Computed successfully. Mean diff=44780, median diff=0.530951. 95% bootstrap CI for mean diff: [-158.193, 134378]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44780 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44780 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426857 | 1 | no | NA | 44780 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44780 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.30336e-07 | 2.08022e-06 | yes | NA | 25188 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337941 | 1 | no | 0.276818 | 25188 | Computed successfully. Mean diff=25188, median diff=-0.0463994. 95% bootstrap CI for mean diff: [-220.099, 75752.4]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 25188 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 25188 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.60314 | 1 | no | NA | 25188 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 25188 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20903e-07 | 2.08022e-06 | yes | NA | 41981.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336848 | 1 | no | 0.27747 | 41981.3 | Computed successfully. Mean diff=41981.3, median diff=-0.000276272. 95% bootstrap CI for mean diff: [-167.681, 126001]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 41981.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41981.3 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.447055 | 1 | no | NA | 41981.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41981.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25233e-07 | 2.08022e-06 | yes | NA | 32844.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337635 | 1 | no | 0.277001 | 32844.3 | Computed successfully. Mean diff=32844.3, median diff=0.0402651. 95% bootstrap CI for mean diff: [-215.377, 98709]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 32844.3 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 32844.3 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.586541 | 1 | no | NA | 32844.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32844.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.032 | 0.0171149 | yes | Computed successfully. |
| repeated_measures_anova | 1.00111 | 0.416264 | no | Computed successfully. |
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
