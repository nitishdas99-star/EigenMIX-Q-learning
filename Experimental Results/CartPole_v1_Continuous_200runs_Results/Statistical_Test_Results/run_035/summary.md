# Statistical Summary: run_035.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20183e-07 | 2.08073e-06 | yes | NA | 44440.7 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336751 | 1 | no | 0.277528 | 44440.7 | Computed successfully. Mean diff=44440.7, median diff=0.21027. 95% bootstrap CI for mean diff: [-159.367, 133360]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44440.7 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44440.7 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.427057 | 1 | no | NA | 44440.7 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44440.7 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.26433e-07 | 2.08073e-06 | yes | NA | 30268 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337813 | 1 | no | 0.276894 | 30268 | Computed successfully. Mean diff=30268, median diff=-0.024422. 95% bootstrap CI for mean diff: [-222.211, 90994]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 30268 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 30268 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.60314 | 1 | no | NA | 30268 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 30268 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20983e-07 | 2.08073e-06 | yes | NA | 41894.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336865 | 1 | no | 0.27746 | 41894.1 | Computed successfully. Mean diff=41894.1, median diff=0.0419431. 95% bootstrap CI for mean diff: [-169.042, 125742]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 41894.1 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 41894.1 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.453855 | 1 | no | NA | 41894.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41894.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.28203e-07 | 2.08073e-06 | yes | NA | 28293.4 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337705 | 1 | no | 0.276959 | 28293.4 | Computed successfully. Mean diff=28293.4, median diff=0.0164591. 95% bootstrap CI for mean diff: [-213.284, 85050.9]. |
| HetUp-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 28293.4 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 28293.4 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.586241 | 1 | no | NA | 28293.4 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28293.4 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 14.976 | 0.00475125 | yes | Computed successfully. |
| repeated_measures_anova | 1.00099 | 0.416325 | no | Computed successfully. |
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
