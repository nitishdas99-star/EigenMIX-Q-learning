# Statistical Summary: run_186.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20085e-07 | 2.08034e-06 | yes | NA | 44656.8 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336759 | 1 | no | 0.277523 | 44656.8 | Computed successfully. Mean diff=44656.8, median diff=0.387723. 95% bootstrap CI for mean diff: [-160.046, 134009]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.3396 | 1 | no | 0.318681 | 44656.8 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44656.8 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.423358 | 1 | no | NA | 44656.8 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44656.8 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.25519e-07 | 2.08034e-06 | yes | NA | 31499.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337752 | 1 | no | 0.27693 | 31499.2 | Computed successfully. Mean diff=31499.2, median diff=-0.147234. 95% bootstrap CI for mean diff: [-220.158, 94683.6]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 31499.2 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 31499.2 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.60184 | 1 | no | NA | 31499.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 31499.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20974e-07 | 2.08034e-06 | yes | NA | 41880.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336858 | 1 | no | 0.277464 | 41880.3 | Computed successfully. Mean diff=41880.3, median diff=0.0178383. 95% bootstrap CI for mean diff: [-168.921, 125699]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 41880.3 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 41880.3 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.453855 | 1 | no | NA | 41880.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41880.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27895e-07 | 2.08034e-06 | yes | NA | 28868.2 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337669 | 1 | no | 0.27698 | 28868.2 | Computed successfully. Mean diff=28868.2, median diff=-0.0690099. 95% bootstrap CI for mean diff: [-211.886, 86774.7]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 28868.2 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 28868.2 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.587141 | 1 | no | NA | 28868.2 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28868.2 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.112 | 0.0385827 | yes | Computed successfully. |
| repeated_measures_anova | 1.00089 | 0.416377 | no | Computed successfully. |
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
