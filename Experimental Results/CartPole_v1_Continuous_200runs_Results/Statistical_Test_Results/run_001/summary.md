# Statistical Summary: run_001.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20202e-07 | 2.08081e-06 | yes | NA | 44281.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336758 | 1 | no | 0.277524 | 44281.8 | Computed successfully. Mean diff=44281.8, median diff=0.683307. 95% bootstrap CI for mean diff: [-160.429, 132884]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44281.8 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44281.8 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.421758 | 1 | no | NA | 44281.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44281.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.31086e-07 | 2.08081e-06 | yes | NA | 24628.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338144 | 1 | no | 0.276697 | 24628.5 | Computed successfully. Mean diff=24628.5, median diff=0.0592151. 95% bootstrap CI for mean diff: [-228.355, 74091.3]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 24628.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 24628.5 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.621838 | 1 | no | NA | 24628.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 24628.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20933e-07 | 2.08081e-06 | yes | NA | 41967.2 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336887 | 1 | no | 0.277447 | 41967.2 | Computed successfully. Mean diff=41967.2, median diff=-0.0323668. 95% bootstrap CI for mean diff: [-171.254, 125966]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 41967.2 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41967.2 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.462554 | 1 | no | NA | 41967.2 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41967.2 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.26657e-07 | 2.08081e-06 | yes | NA | 29839.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337642 | 1 | no | 0.276996 | 29839.7 | Computed successfully. Mean diff=29839.7, median diff=0.211847. 95% bootstrap CI for mean diff: [-210.785, 89685.3]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 29839.7 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 29839.7 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.577242 | 1 | no | NA | 29839.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 29839.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.888 | 0.00766123 | yes | Computed successfully. |
| repeated_measures_anova | 1.00125 | 0.416189 | no | Computed successfully. |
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
