# Statistical Summary: run_188.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20062e-07 | 2.08025e-06 | yes | NA | 44715.5 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336761 | 1 | no | 0.277522 | 44715.5 | Computed successfully. Mean diff=44715.5, median diff=0.47499. 95% bootstrap CI for mean diff: [-160.369, 134186]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44715.5 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44715.5 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.422858 | 1 | no | NA | 44715.5 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44715.5 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.25708e-07 | 2.08025e-06 | yes | NA | 31749.3 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.33785 | 1 | no | 0.276872 | 31749.3 | Computed successfully. Mean diff=31749.3, median diff=-0.0230568. 95% bootstrap CI for mean diff: [-228.867, 95447.6]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 31749.3 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 31749.3 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.617538 | 1 | no | NA | 31749.3 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 31749.3 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.21103e-07 | 2.08025e-06 | yes | NA | 41398.7 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336865 | 1 | no | 0.27746 | 41398.7 | Computed successfully. Mean diff=41398.7, median diff=-0.0112899. 95% bootstrap CI for mean diff: [-170.173, 124257]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 41398.7 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41398.7 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.463554 | 1 | no | NA | 41398.7 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41398.7 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.25807e-07 | 2.08025e-06 | yes | NA | 32307 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337645 | 1 | no | 0.276995 | 32307 | Computed successfully. Mean diff=32307, median diff=0.00673893. 95% bootstrap CI for mean diff: [-217.461, 97096.4]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 32307 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 32307 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.593241 | 1 | no | NA | 32307 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 32307 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.968 | 0.0175908 | yes | Computed successfully. |
| repeated_measures_anova | 1.00064 | 0.416505 | no | Computed successfully. |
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
