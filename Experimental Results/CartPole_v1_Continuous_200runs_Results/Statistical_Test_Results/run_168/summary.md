# Statistical Summary: run_168.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20193e-07 | 2.08077e-06 | yes | NA | 44239.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336772 | 1 | no | 0.277516 | 44239.4 | Computed successfully. Mean diff=44239.4, median diff=0.195331. 95% bootstrap CI for mean diff: [-161.273, 132760]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.375732 | 1 | no | 0.296703 | 44239.4 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44239.4 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.425157 | 1 | no | NA | 44239.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44239.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.32488e-07 | 2.08077e-06 | yes | NA | 27672.5 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338366 | 1 | no | 0.276565 | 27672.5 | Computed successfully. Mean diff=27672.5, median diff=0.0297054. 95% bootstrap CI for mean diff: [-290.497, 83285]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 27672.5 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 27672.5 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.60344 | 1 | no | NA | 27672.5 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27672.5 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.23842e-07 | 2.08077e-06 | yes | NA | 42116.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.337241 | 1 | no | 0.277236 | 42116.5 | Computed successfully. Mean diff=42116.5, median diff=-0.131353. 95% bootstrap CI for mean diff: [-243.52, 126500]. |
| NASH-QL | wilcoxon_signed_rank | 0.735352 | 1 | no | 0.120879 | 42116.5 | Computed successfully. |
| NASH-QL | sign_test | 0.581055 | 1 | no | -0.230769 | 42116.5 | Wins=5, losses=8, ties=0. |
| NASH-QL | permutation_test | 0.534747 | 1 | no | NA | 42116.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42116.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.28529e-07 | 2.08077e-06 | yes | NA | 31847.6 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.33795 | 1 | no | 0.276813 | 31847.6 | Computed successfully. Mean diff=31847.6, median diff=-0.162246. 95% bootstrap CI for mean diff: [-263.822, 95773.1]. |
| HetUp-QL | wilcoxon_signed_rank | 0.839355 | 1 | no | 0.0769231 | 31847.6 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | -0.0769231 | 31847.6 | Wins=6, losses=7, ties=0. |
| HetUp-QL | permutation_test | 0.591641 | 1 | no | NA | 31847.6 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 31847.6 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 9.47692 | 0.0502236 | no | Computed successfully. |
| repeated_measures_anova | 1.00019 | 0.416739 | no | Computed successfully. |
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
