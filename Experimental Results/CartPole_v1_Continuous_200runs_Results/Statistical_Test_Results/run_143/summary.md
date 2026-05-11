# Statistical Summary: run_143.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20206e-07 | 2.08083e-06 | yes | NA | 44409 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336748 | 1 | no | 0.27753 | 44409 | Computed successfully. Mean diff=44409, median diff=0.591112. 95% bootstrap CI for mean diff: [-159.251, 133264]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44409 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44409 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.424958 | 1 | no | NA | 44409 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44409 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28117e-07 | 2.08083e-06 | yes | NA | 27802.6 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338 | 1 | no | 0.276783 | 27802.6 | Computed successfully. Mean diff=27802.6, median diff=0.258358. 95% bootstrap CI for mean diff: [-228.461, 83611.5]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 27802.6 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 27802.6 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.607239 | 1 | no | NA | 27802.6 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27802.6 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21172e-07 | 2.08083e-06 | yes | NA | 41432.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336859 | 1 | no | 0.277464 | 41432.6 | Computed successfully. Mean diff=41432.6, median diff=0.00341133. 95% bootstrap CI for mean diff: [-168.916, 124357]. |
| NASH-QL | wilcoxon_signed_rank | 0.541748 | 1 | no | 0.208791 | 41432.6 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41432.6 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.446755 | 1 | no | NA | 41432.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41432.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25235e-07 | 2.08083e-06 | yes | NA | 32339.5 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337569 | 1 | no | 0.27704 | 32339.5 | Computed successfully. Mean diff=32339.5, median diff=0.104131. 95% bootstrap CI for mean diff: [-210.015, 97182.7]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 32339.5 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 32339.5 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.577942 | 1 | no | NA | 32339.5 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32339.5 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.168 | 0.0247394 | yes | Computed successfully. |
| repeated_measures_anova | 1.00098 | 0.416331 | no | Computed successfully. |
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
