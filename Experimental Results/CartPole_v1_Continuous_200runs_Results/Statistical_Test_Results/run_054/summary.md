# Statistical Summary: run_054.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20069e-07 | 2.08028e-06 | yes | NA | 44680 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336762 | 1 | no | 0.277522 | 44680 | Computed successfully. Mean diff=44680, median diff=0.410633. 95% bootstrap CI for mean diff: [-159.906, 134080]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.273438 | 1 | no | 0.362637 | 44680 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44680 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426857 | 1 | no | NA | 44680 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44680 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28746e-07 | 2.08028e-06 | yes | NA | 26978.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337921 | 1 | no | 0.27683 | 26978.7 | Computed successfully. Mean diff=26978.7, median diff=-0.0270488. 95% bootstrap CI for mean diff: [-222.22, 81127.2]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 26978.7 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 26978.7 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.60314 | 1 | no | NA | 26978.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 26978.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20836e-07 | 2.08028e-06 | yes | NA | 42081.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336862 | 1 | no | 0.277462 | 42081.3 | Computed successfully. Mean diff=42081.3, median diff=0.0686482. 95% bootstrap CI for mean diff: [-169.25, 126302]. |
| NASH-QL | wilcoxon_signed_rank | 0.454834 | 1 | no | 0.252747 | 42081.3 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 42081.3 | Wins=8, losses=5, ties=0. |
| NASH-QL | permutation_test | 0.461654 | 1 | no | NA | 42081.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42081.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27728e-07 | 2.08028e-06 | yes | NA | 29211.8 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337711 | 1 | no | 0.276955 | 29211.8 | Computed successfully. Mean diff=29211.8, median diff=0.144562. 95% bootstrap CI for mean diff: [-215.645, 87809.7]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 29211.8 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 29211.8 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.585841 | 1 | no | NA | 29211.8 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 29211.8 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.728 | 0.00821573 | yes | Computed successfully. |
| repeated_measures_anova | 1.00115 | 0.41624 | no | Computed successfully. |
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
