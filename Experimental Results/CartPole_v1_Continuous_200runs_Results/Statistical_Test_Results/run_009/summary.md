# Statistical Summary: run_009.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20178e-07 | 2.08071e-06 | yes | NA | 44284.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336768 | 1 | no | 0.277518 | 44284.3 | Computed successfully. Mean diff=44284.3, median diff=0.531596. 95% bootstrap CI for mean diff: [-161.042, 132894]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44284.3 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44284.3 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.425957 | 1 | no | NA | 44284.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44284.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28876e-07 | 2.08071e-06 | yes | NA | 26947.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338105 | 1 | no | 0.27672 | 26947.1 | Computed successfully. Mean diff=26947.1, median diff=0.0515065. 95% bootstrap CI for mean diff: [-233.553, 81055.1]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 26947.1 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 26947.1 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.633937 | 1 | no | NA | 26947.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 26947.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.212e-07 | 2.08071e-06 | yes | NA | 41087.9 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336889 | 1 | no | 0.277445 | 41087.9 | Computed successfully. Mean diff=41087.9, median diff=0.174031. 95% bootstrap CI for mean diff: [-171.428, 123329]. |
| NASH-QL | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 41087.9 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 41087.9 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.460554 | 1 | no | NA | 41087.9 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41087.9 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.28125e-07 | 2.08071e-06 | yes | NA | 28319 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337805 | 1 | no | 0.276899 | 28319 | Computed successfully. Mean diff=28319, median diff=0.12839. 95% bootstrap CI for mean diff: [-220.632, 85140.5]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 28319 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 28319 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.593541 | 1 | no | NA | 28319 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28319 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.248 | 0.0101255 | yes | Computed successfully. |
| repeated_measures_anova | 1.00111 | 0.416263 | no | Computed successfully. |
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
