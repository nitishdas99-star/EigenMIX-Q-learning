# Statistical Summary: run_026.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20178e-07 | 2.08071e-06 | yes | NA | 44246.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336775 | 1 | no | 0.277514 | 44246.8 | Computed successfully. Mean diff=44246.8, median diff=0.340906. 95% bootstrap CI for mean diff: [-161.286, 132783]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44246.8 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44246.8 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426757 | 1 | no | NA | 44246.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44246.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.26852e-07 | 2.08071e-06 | yes | NA | 28724.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338139 | 1 | no | 0.2767 | 28724.5 | Computed successfully. Mean diff=28724.5, median diff=0.0541844. 95% bootstrap CI for mean diff: [-235.873, 86396.3]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 28724.5 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 28724.5 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.647835 | 1 | no | NA | 28724.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 28724.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20886e-07 | 2.08071e-06 | yes | NA | 41885.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336893 | 1 | no | 0.277444 | 41885.4 | Computed successfully. Mean diff=41885.4, median diff=-0.0218912. 95% bootstrap CI for mean diff: [-171.322, 125721]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 41885.4 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41885.4 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.470153 | 1 | no | NA | 41885.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41885.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.2575e-07 | 2.08071e-06 | yes | NA | 30662.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.3378 | 1 | no | 0.276902 | 30662.7 | Computed successfully. Mean diff=30662.7, median diff=0.0758033. 95% bootstrap CI for mean diff: [-221.213, 92177.6]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 30662.7 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 30662.7 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.593241 | 1 | no | NA | 30662.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 30662.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.168 | 0.0247394 | yes | Computed successfully. |
| repeated_measures_anova | 1.00084 | 0.416403 | no | Computed successfully. |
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
