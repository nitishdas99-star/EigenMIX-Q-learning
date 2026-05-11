# Statistical Summary: run_069.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16154e-07 | 2.06058e-06 | yes | NA | 67373.2 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.33748 | 1 | no | 0.277093 | 67373.2 | Computed successfully. Mean diff=67373.2, median diff=0.485312. 95% bootstrap CI for mean diff: [-317.366, 202369]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 67373.2 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67373.2 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.521348 | 1 | no | NA | 67373.2 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67373.2 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.16301e-07 | 2.06058e-06 | yes | NA | 52362.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338098 | 1 | no | 0.276725 | 52362.7 | Computed successfully. Mean diff=52362.7, median diff=0.0535302. 95% bootstrap CI for mean diff: [-305.476, 157421]. |
| TPN | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 52362.7 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 52362.7 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.765423 | 1 | no | NA | 52362.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 52362.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.15146e-07 | 2.06058e-06 | yes | NA | 64762.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337429 | 1 | no | 0.277123 | 64762.7 | Computed successfully. Mean diff=64762.7, median diff=0.0331526. 95% bootstrap CI for mean diff: [-266.245, 194502]. |
| NASH-QL | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 64762.7 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 64762.7 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.530547 | 1 | no | NA | 64762.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64762.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.15922e-07 | 2.06058e-06 | yes | NA | 51105.7 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337916 | 1 | no | 0.276833 | 51105.7 | Computed successfully. Mean diff=51105.7, median diff=0.0454619. 95% bootstrap CI for mean diff: [-261.308, 153596]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 51105.7 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 51105.7 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.721928 | 1 | no | NA | 51105.7 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 51105.7 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.04615 | 0.0599562 | no | Computed successfully. |
| repeated_measures_anova | 0.997855 | 0.417955 | no | Computed successfully. |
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
