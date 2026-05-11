# Statistical Summary: run_031.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.20201e-07 | 2.0808e-06 | yes | NA | 44411.4 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.336748 | 1 | no | 0.27753 | 44411.4 | Computed successfully. Mean diff=44411.4, median diff=0.358177. 95% bootstrap CI for mean diff: [-159.157, 133272]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.30542 | 1 | no | 0.340659 | 44411.4 | Computed successfully. |
| EAC-TD3 | sign_test | 1 | 1 | no | 0.0769231 | 44411.4 | Wins=7, losses=6, ties=0. |
| EAC-TD3 | permutation_test | 0.424858 | 1 | no | NA | 44411.4 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | 44411.4 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.28095e-07 | 2.0808e-06 | yes | NA | 27320.7 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.337927 | 1 | no | 0.276826 | 27320.7 | Computed successfully. Mean diff=27320.7, median diff=-0.0888682. 95% bootstrap CI for mean diff: [-221.094, 82154.2]. |
| TPN | wilcoxon_signed_rank | 0.786865 | 1 | no | 0.0989011 | 27320.7 | Computed successfully. |
| TPN | sign_test | 1 | 1 | no | -0.0769231 | 27320.7 | Wins=6, losses=7, ties=0. |
| TPN | permutation_test | 0.60084 | 1 | no | NA | 27320.7 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | 27320.7 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.2115e-07 | 2.0808e-06 | yes | NA | 41567 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.336861 | 1 | no | 0.277463 | 41567 | Computed successfully. Mean diff=41567, median diff=-0.10715. 95% bootstrap CI for mean diff: [-169.021, 124761]. |
| NASH-QL | wilcoxon_signed_rank | 0.684814 | 1 | no | 0.142857 | 41567 | Computed successfully. |
| NASH-QL | sign_test | 1 | 1 | no | -0.0769231 | 41567 | Wins=6, losses=7, ties=0. |
| NASH-QL | permutation_test | 0.455554 | 1 | no | NA | 41567 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 41567 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.27613e-07 | 2.0808e-06 | yes | NA | 28868.3 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.337728 | 1 | no | 0.276945 | 28868.3 | Computed successfully. Mean diff=28868.3, median diff=0.141116. 95% bootstrap CI for mean diff: [-215.217, 86779.6]. |
| HetUp-QL | wilcoxon_signed_rank | 0.587891 | 1 | no | 0.186813 | 28868.3 | Computed successfully. |
| HetUp-QL | sign_test | 0.581055 | 1 | no | 0.230769 | 28868.3 | Wins=8, losses=5, ties=0. |
| HetUp-QL | permutation_test | 0.584642 | 1 | no | NA | 28868.3 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | 28868.3 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 11.968 | 0.0175908 | yes | Computed successfully. |
| repeated_measures_anova | 1.00116 | 0.416235 | no | Computed successfully. |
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
