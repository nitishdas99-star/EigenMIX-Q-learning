# Statistical Summary: run_063.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20182e-07 | 2.08073e-06 | yes | NA | 44360 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336758 | 1 | no | 0.277524 | 44360 | Computed successfully. Mean diff=44360, median diff=0.206401. 95% bootstrap CI for mean diff: [-159.606, 133120]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44360 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44360 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.428257 | 1 | no | NA | 44360 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44360 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.25329e-07 | 2.08073e-06 | yes | NA | 31478.2 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337752 | 1 | no | 0.276931 | 31478.2 | Computed successfully. Mean diff=31478.2, median diff=-0.124559. 95% bootstrap CI for mean diff: [-219.437, 94620.7]. |
| TPN | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 31478.2 | Computed successfully. |
| TPN | sign_test | 0.581055 | 1 | no | -0.230769 | 31478.2 | Wins=5, losses=8, ties=0. |
| TPN | permutation_test | 0.59814 | 1 | no | NA | 31478.2 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 31478.2 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20732e-07 | 2.08073e-06 | yes | NA | 42413.1 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336879 | 1 | no | 0.277452 | 42413.1 | Computed successfully. Mean diff=42413.1, median diff=-0.0673684. 95% bootstrap CI for mean diff: [-169.968, 127301]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 42413.1 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 42413.1 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.455554 | 1 | no | NA | 42413.1 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42413.1 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.26557e-07 | 2.08073e-06 | yes | NA | 30562.6 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337725 | 1 | no | 0.276947 | 30562.6 | Computed successfully. Mean diff=30562.6, median diff=-0.0560427. 95% bootstrap CI for mean diff: [-218.673, 91867.5]. |
| HetUp-QL | wilcoxon_signed_rank | 0.892578 | 1 | no | 0.0549451 | 30562.6 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 30562.6 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.59684 | 1 | no | NA | 30562.6 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 30562.6 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 10.72 | 0.0298978 | yes | Computed successfully. |
| repeated_measures_anova | 1.00076 | 0.416442 | no | Computed successfully. |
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
