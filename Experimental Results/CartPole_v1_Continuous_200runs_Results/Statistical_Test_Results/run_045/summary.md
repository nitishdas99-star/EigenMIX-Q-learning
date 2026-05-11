# Statistical Summary: run_045.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.16024e-07 | 2.0641e-06 | yes | NA | 67772.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.337495 | 1 | no | 0.277084 | 67772.4 | Computed successfully. Mean diff=67772.4, median diff=0.285493. 95% bootstrap CI for mean diff: [-320.47, 203571]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 67772.4 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 67772.4 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.516348 | 1 | no | NA | 67772.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 67772.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.18343e-07 | 2.0641e-06 | yes | NA | 53198.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33832 | 1 | no | 0.276592 | 53198.2 | Computed successfully. Mean diff=53198.2, median diff=0.189875. 95% bootstrap CI for mean diff: [-391.531, 160008]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 53198.2 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 53198.2 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.723828 | 1 | no | NA | 53198.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 53198.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.16458e-07 | 2.0641e-06 | yes | NA | 64554.3 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337598 | 1 | no | 0.277022 | 64554.3 | Computed successfully. Mean diff=64554.3, median diff=-0.0147411. 95% bootstrap CI for mean diff: [-329.956, 193938]. |
| NASH-QL | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 64554.3 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 64554.3 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.534447 | 1 | no | NA | 64554.3 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 64554.3 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.18257e-07 | 2.0641e-06 | yes | NA | 54939.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33828 | 1 | no | 0.276616 | 54939.1 | Computed successfully. Mean diff=54939.1, median diff=-0.011436. 95% bootstrap CI for mean diff: [-388.632, 165231]. |
| HetUp-QL | wilcoxon_signed_rank | 1 | 1 | no | 0.010989 | 54939.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 54939.1 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.732027 | 1 | no | NA | 54939.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 54939.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 8.61538 | 0.0714659 | no | Computed successfully. |
| repeated_measures_anova | 0.99719 | 0.418302 | no | Computed successfully. |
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
