# Statistical Summary: run_096.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20212e-07 | 2.08085e-06 | yes | NA | 44370.2 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336749 | 1 | no | 0.277529 | 44370.2 | Computed successfully. Mean diff=44370.2, median diff=0.397933. 95% bootstrap CI for mean diff: [-159.442, 133148]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.216309 | 0.865234 | no | 0.406593 | 44370.2 | Computed successfully. |
| EAC-TD3 | sign_test | 0.266846 | 1 | no | 0.384615 | 44370.2 | Wins=9, losses=4, ties=0. |
| EAC-TD3 | permutation_test | 0.421858 | 1 | no | NA | 44370.2 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44370.2 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28293e-07 | 2.08085e-06 | yes | NA | 27593 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337836 | 1 | no | 0.276881 | 27593 | Computed successfully. Mean diff=27593, median diff=0.214702. 95% bootstrap CI for mean diff: [-218.537, 82963]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 27593 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 27593 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.60214 | 1 | no | NA | 27593 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27593 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20773e-07 | 2.08085e-06 | yes | NA | 42461.8 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.33686 | 1 | no | 0.277463 | 42461.8 | Computed successfully. Mean diff=42461.8, median diff=0.0399289. 95% bootstrap CI for mean diff: [-168.931, 127444]. |
| NASH-QL | wilcoxon_signed_rank | 0.497314 | 1 | no | 0.230769 | 42461.8 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 42461.8 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.445555 | 1 | no | NA | 42461.8 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42461.8 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25333e-07 | 2.08085e-06 | yes | NA | 32418.5 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337541 | 1 | no | 0.277056 | 32418.5 | Computed successfully. Mean diff=32418.5, median diff=0.10677. 95% bootstrap CI for mean diff: [-209.884, 97416.4]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 32418.5 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 32418.5 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.577242 | 1 | no | NA | 32418.5 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32418.5 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 8.992 | 0.0612998 | no | Computed successfully. |
| repeated_measures_anova | 1.001 | 0.416321 | no | Computed successfully. |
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
