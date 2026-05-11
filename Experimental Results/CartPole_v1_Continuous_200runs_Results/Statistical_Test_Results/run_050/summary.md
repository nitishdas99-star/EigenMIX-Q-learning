# Statistical Summary: run_050.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.2007e-07 | 2.08028e-06 | yes | NA | 44783 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336747 | 1 | no | 0.277531 | 44783 | Computed successfully. Mean diff=44783, median diff=0.42604. 95% bootstrap CI for mean diff: [-158.069, 134386]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44783 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44783 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.426257 | 1 | no | NA | 44783 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44783 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.30545e-07 | 2.08028e-06 | yes | NA | 25619.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33798 | 1 | no | 0.276795 | 25619.3 | Computed successfully. Mean diff=25619.3, median diff=0.0952879. 95% bootstrap CI for mean diff: [-223.577, 77052.5]. |
| TPN | wilcoxon_signed_rank | 0.635498 | 1 | no | 0.164835 | 25619.3 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | 0.230769 | 25619.3 | Wins=8, losses=5, ties=0. |
| TPN | permutation_test | 0.60214 | 1 | no | NA | 25619.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 25619.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21212e-07 | 2.08028e-06 | yes | NA | 41335.4 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336842 | 1 | no | 0.277474 | 41335.4 | Computed successfully. Mean diff=41335.4, median diff=0.0342782. 95% bootstrap CI for mean diff: [-168.073, 124063]. |
| NASH-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 41335.4 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 41335.4 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.447055 | 1 | no | NA | 41335.4 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41335.4 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.28419e-07 | 2.08028e-06 | yes | NA | 28537.1 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337671 | 1 | no | 0.276979 | 28537.1 | Computed successfully. Mean diff=28537.1, median diff=0.0864414. 95% bootstrap CI for mean diff: [-213.586, 85781.7]. |
| HetUp-QL | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 28537.1 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 28537.1 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.59604 | 1 | no | NA | 28537.1 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28537.1 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.696 | 0.045872 | yes | Computed successfully. |
| repeated_measures_anova | 1.00134 | 0.416143 | no | Computed successfully. |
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
