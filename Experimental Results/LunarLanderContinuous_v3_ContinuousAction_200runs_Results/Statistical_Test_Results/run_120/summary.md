# Statistical Summary: run_120.csv

- Reference technique: `EigenMIX-QL`
- Comparison techniques: `EAC-TD3, TPN, NASH-QL, HetUp-QL`
- Rows: `13`
- Columns: `6`
- Replicate values detected: `no`

## Pairwise Results

| Comparison | Test | Raw p | Corrected p | Significant | Effect Size | Mean Diff | Notes |
|---|---|---:|---:|---|---:|---:|---|
| EAC-TD3 | shapiro_wilk | 5.54708e-07 | 2.10698e-06 | yes | NA | -4285.6 | Differences may deviate from normality. |
| EAC-TD3 | paired_t_test | 0.326946 | 1 | no | -0.28345 | -4285.6 | Computed successfully. Mean diff=-4285.6, median diff=-57.5659. 95% bootstrap CI for mean diff: [-12702.4, -35.8296]. |
| EAC-TD3 | wilcoxon_signed_rank | 0.00341797 | 0.00732422 | yes | -0.868132 | -4285.6 | Computed successfully. |
| EAC-TD3 | sign_test | 0.0922852 | 0.0922852 | no | -0.538462 | -4285.6 | Wins=3, losses=10, ties=0. |
| EAC-TD3 | permutation_test | 0.0019998 | 0.00479952 | yes | NA | -4285.6 | Computed with 10000 permutations and seed=42. |
| EAC-TD3 | bootstrap_mean_difference_ci | NA | NA | no | NA | -4285.6 | Bootstrap CI based on 10000 samples and seed=42. |
| TPN | shapiro_wilk | 5.29577e-07 | 2.10698e-06 | yes | NA | -6426.65 | Differences may deviate from normality. |
| TPN | paired_t_test | 0.332123 | 1 | no | -0.280307 | -6426.65 | Computed successfully. Mean diff=-6426.65, median diff=-37.1851. 95% bootstrap CI for mean diff: [-19176.8, -23.2432]. |
| TPN | wilcoxon_signed_rank | 0.00244141 | 0.00732422 | yes | -0.89011 | -6426.65 | Computed successfully. |
| TPN | sign_test | 0.0224609 | 0.0673828 | no | -0.692308 | -6426.65 | Wins=2, losses=11, ties=0. |
| TPN | permutation_test | 0.00159984 | 0.00479952 | yes | NA | -6426.65 | Computed with 10000 permutations and seed=42. |
| TPN | bootstrap_mean_difference_ci | NA | NA | no | NA | -6426.65 | Bootstrap CI based on 10000 samples and seed=42. |
| NASH-QL | shapiro_wilk | 5.26746e-07 | 2.10698e-06 | yes | NA | -7196.73 | Differences may deviate from normality. |
| NASH-QL | paired_t_test | 0.332775 | 1 | no | -0.279914 | -7196.73 | Computed successfully. Mean diff=-7196.73, median diff=-29.0111. 95% bootstrap CI for mean diff: [-21490.6, -20.7735]. |
| NASH-QL | wilcoxon_signed_rank | 0.000732422 | 0.00292969 | yes | -0.956044 | -7196.73 | Computed successfully. |
| NASH-QL | sign_test | 0.00341797 | 0.0136719 | yes | -0.846154 | -7196.73 | Wins=1, losses=12, ties=0. |
| NASH-QL | permutation_test | 0.00069993 | 0.00279972 | yes | NA | -7196.73 | Computed with 10000 permutations and seed=42. |
| NASH-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | -7196.73 | Bootstrap CI based on 10000 samples and seed=42. |
| HetUp-QL | shapiro_wilk | 5.46866e-07 | 2.10698e-06 | yes | NA | -7215.81 | Differences may deviate from normality. |
| HetUp-QL | paired_t_test | 0.335207 | 1 | no | -0.278452 | -7215.81 | Computed successfully. Mean diff=-7215.81, median diff=-22.5951. 95% bootstrap CI for mean diff: [-21630.7, 46.2494]. |
| HetUp-QL | wilcoxon_signed_rank | 0.0214844 | 0.0214844 | yes | -0.714286 | -7215.81 | Computed successfully. |
| HetUp-QL | sign_test | 0.0224609 | 0.0673828 | no | -0.692308 | -7215.81 | Wins=2, losses=11, ties=0. |
| HetUp-QL | permutation_test | 0.250475 | 0.250475 | no | NA | -7215.81 | Computed with 10000 permutations and seed=42. |
| HetUp-QL | bootstrap_mean_difference_ci | NA | NA | no | NA | -7215.81 | Bootstrap CI based on 10000 samples and seed=42. |

## Global Tests

| Test | Statistic | p-value | Significant | Notes |
|---|---:|---:|---|---|
| friedman_test | 13.3659 | 0.00961985 | yes | Computed successfully. |
| repeated_measures_anova | 1.01245 | 0.410406 | no | Computed successfully. |
| chi_square_contingency | NA | NA | no | Skipped: negative values detected. |
| two_proportion_z_test | NA | NA | no | Skipped: denominator information not provided in metric-style CSV. |

## Data Quality

- Missing technique cells: `0`
- Non-numeric technique cells: `0`
- Rows dropped per comparison:
  - `EAC-TD3`: `0`
  - `TPN`: `0`
  - `NASH-QL`: `0`
  - `HetUp-QL`: `0`
