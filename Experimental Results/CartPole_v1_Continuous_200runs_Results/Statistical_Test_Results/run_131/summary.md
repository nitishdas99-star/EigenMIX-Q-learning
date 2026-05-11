# Statistical Summary: run_131.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20047e-07 | 2.08019e-06 | yes | NA | 44776.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336758 | 1 | no | 0.277524 | 44776.6 | Computed successfully. Mean diff=44776.6, median diff=0.596927. 95% bootstrap CI for mean diff: [-160, 134369]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44776.6 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44776.6 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.423958 | 1 | no | NA | 44776.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44776.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.30236e-07 | 2.08019e-06 | yes | NA | 25540.9 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337898 | 1 | no | 0.276844 | 25540.9 | Computed successfully. Mean diff=25540.9, median diff=0.0567706. 95% bootstrap CI for mean diff: [-217.839, 76804.6]. |
| TPN | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 25540.9 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 25540.9 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.60284 | 1 | no | NA | 25540.9 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 25540.9 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21305e-07 | 2.08019e-06 | yes | NA | 41147.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336858 | 1 | no | 0.277464 | 41147.5 | Computed successfully. Mean diff=41147.5, median diff=0.037688. 95% bootstrap CI for mean diff: [-168.874, 123501]. |
| NASH-QL | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 41147.5 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41147.5 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.452355 | 1 | no | NA | 41147.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41147.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.28106e-07 | 2.08019e-06 | yes | NA | 29278.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337766 | 1 | no | 0.276922 | 29278.1 | Computed successfully. Mean diff=29278.1, median diff=0.119883. 95% bootstrap CI for mean diff: [-219.763, 88017.6]. |
| HetUp-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 29278.1 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 29278.1 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.60214 | 1 | no | NA | 29278.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 29278.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.92 | 0.041797 | yes | Computed successfully. |
| repeated_measures_anova | 1.00121 | 0.41621 | no | Computed successfully. |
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
