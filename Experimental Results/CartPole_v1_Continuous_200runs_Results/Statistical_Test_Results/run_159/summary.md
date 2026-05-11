# Statistical Summary: run_159.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.19968e-07 | 2.07987e-06 | yes | NA | 44809.3 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336781 | 1 | no | 0.27751 | 44809.3 | Computed successfully. Mean diff=44809.3, median diff=0.371113. 95% bootstrap CI for mean diff: [-162.223, 134471]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.243896 | 0.975586 | no | 0.384615 | 44809.3 | Computed successfully. |
| EAC-TD3 | sign_test | 0.581055 | 1 | no | 0.230769 | 44809.3 | Wins=8, losses=5, ties=0. |
| EAC-TD3 | permutation_test | 0.425657 | 1 | no | NA | 44809.3 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44809.3 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.30415e-07 | 2.07987e-06 | yes | NA | 25046.1 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.338007 | 1 | no | 0.276779 | 25046.1 | Computed successfully. Mean diff=25046.1, median diff=0.149277. 95% bootstrap CI for mean diff: [-222.201, 75330]. |
| TPN | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 25046.1 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | 0.0769231 | 25046.1 | Wins=7, losses=6, ties=0. |
| TPN | permutation_test | 0.60424 | 1 | no | NA | 25046.1 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 25046.1 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.20636e-07 | 2.07987e-06 | yes | NA | 42560.5 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336893 | 1 | no | 0.277443 | 42560.5 | Computed successfully. Mean diff=42560.5, median diff=0.165275. 95% bootstrap CI for mean diff: [-171.617, 127746]. |
| NASH-QL | wilcoxon_signed_rank | 0.414307 | 1 | no | 0.274725 | 42560.5 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | 0.0769231 | 42560.5 | Wins=7, losses=6, ties=0. |
| NASH-QL | permutation_test | 0.461554 | 1 | no | NA | 42560.5 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 42560.5 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.26531e-07 | 2.07987e-06 | yes | NA | 30550.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337769 | 1 | no | 0.27692 | 30550.3 | Computed successfully. Mean diff=30550.3, median diff=0.158682. 95% bootstrap CI for mean diff: [-220.597, 91836.6]. |
| HetUp-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 30550.3 | Computed successfully. |
| HetUp-QL | sign_test | 1 | 1 | no | 0.0769231 | 30550.3 | Wins=7, losses=6, ties=0. |
| HetUp-QL | permutation_test | 0.60244 | 1 | no | NA | 30550.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 30550.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 12.544 | 0.0137328 | yes | Computed successfully. |
| repeated_measures_anova | 1.00109 | 0.41627 | no | Computed successfully. |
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
