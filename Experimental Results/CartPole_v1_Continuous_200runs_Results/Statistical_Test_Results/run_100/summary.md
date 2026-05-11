# Statistical Summary: run_100.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.19894e-07 | 2.07958e-06 | yes | NA | 45288.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336752 | 1 | no | 0.277528 | 45288.3 | Computed successfully. Mean diff=45288.3, median diff=0.307454. 95% bootstrap CI for mean diff: [-159.008, 135902]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.216309 | 0.865234 | no | 0.406593 | 45288.3 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 45288.3 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.421558 | 1 | no | NA | 45288.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 45288.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.35353e-07 | 2.07958e-06 | yes | NA | 27211.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338599 | 1 | no | 0.276426 | 27211.5 | Computed successfully. Mean diff=27211.5, median diff=0.156145. 95% bootstrap CI for mean diff: [-324.563, 81939.3]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 27211.5 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 27211.5 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.60214 | 1 | no | NA | 27211.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27211.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.22521e-07 | 2.07958e-06 | yes | NA | 42633.6 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337081 | 1 | no | 0.277331 | 42633.6 | Computed successfully. Mean diff=42633.6, median diff=-0.0484475. 95% bootstrap CI for mean diff: [-214.358, 128013]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 42633.6 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 42633.6 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.518948 | 1 | no | NA | 42633.6 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42633.6 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.28885e-07 | 2.07958e-06 | yes | NA | 32724.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.338007 | 1 | no | 0.276779 | 32724.1 | Computed successfully. Mean diff=32724.1, median diff=0.138987. 95% bootstrap CI for mean diff: [-282.974, 98421.4]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 32724.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 32724.1 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.59504 | 1 | no | NA | 32724.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32724.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.0769 | 0.025713 | yes | Computed successfully. |
| repeated_measures_anova | 1.00063 | 0.416511 | no | Computed successfully. |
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
