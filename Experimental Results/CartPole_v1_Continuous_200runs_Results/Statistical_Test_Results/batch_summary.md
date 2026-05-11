# Batch Statistical Summary

- CSV files discovered: `200`
- CSV files successfully processed: `200`
- CSV files skipped: `0`

## Significant Findings

| Source File | Reference | Comparison | Test | Corrected p | Mean Diff |
|---|---|---|---|---:|---:|
| run_111.csv | EigenMIX-QL | EAC-TD3 | shapiro_wilk | 2.05409e-06 | 67439.5 |
| run_111.csv | EigenMIX-QL | TPN | shapiro_wilk | 2.05409e-06 | 48868.6 |
| run_111.csv | EigenMIX-QL | NASH-QL | shapiro_wilk | 2.05409e-06 | 64348.7 |
| run_111.csv | EigenMIX-QL | HetUp-QL | shapiro_wilk | 2.05409e-06 | 55670.7 |
| run_190.csv | EigenMIX-QL | EAC-TD3 | shapiro_wilk | 2.05516e-06 | 67415.8 |
| run_190.csv | EigenMIX-QL | TPN | shapiro_wilk | 2.05516e-06 | 51901.4 |
| run_190.csv | EigenMIX-QL | NASH-QL | shapiro_wilk | 2.05516e-06 | 64767.4 |
| run_190.csv | EigenMIX-QL | HetUp-QL | shapiro_wilk | 2.05516e-06 | 50495.5 |
| run_153.csv | EigenMIX-QL | EAC-TD3 | shapiro_wilk | 2.05546e-06 | 67641.8 |
| run_153.csv | EigenMIX-QL | TPN | shapiro_wilk | 2.05546e-06 | 51085.1 |
| run_153.csv | EigenMIX-QL | NASH-QL | shapiro_wilk | 2.05546e-06 | 64869.4 |
| run_153.csv | EigenMIX-QL | HetUp-QL | shapiro_wilk | 2.05546e-06 | 51275.4 |
| run_074.csv | EigenMIX-QL | EAC-TD3 | shapiro_wilk | 2.05589e-06 | 67655.1 |
| run_074.csv | EigenMIX-QL | TPN | shapiro_wilk | 2.05589e-06 | 50702.3 |
| run_074.csv | EigenMIX-QL | NASH-QL | shapiro_wilk | 2.05589e-06 | 64869.5 |
| run_074.csv | EigenMIX-QL | HetUp-QL | shapiro_wilk | 2.05589e-06 | 53761 |
| run_055.csv | EigenMIX-QL | EAC-TD3 | shapiro_wilk | 2.05691e-06 | 67839.3 |
| run_055.csv | EigenMIX-QL | TPN | shapiro_wilk | 2.05691e-06 | 54740.3 |
| run_055.csv | EigenMIX-QL | NASH-QL | shapiro_wilk | 2.05691e-06 | 65747.5 |
| run_055.csv | EigenMIX-QL | HetUp-QL | shapiro_wilk | 2.05691e-06 | 56445.4 |
| run_157.csv | EigenMIX-QL | EAC-TD3 | shapiro_wilk | 2.05696e-06 | 67547.6 |
| run_157.csv | EigenMIX-QL | TPN | shapiro_wilk | 2.05696e-06 | 54060.8 |
| run_157.csv | EigenMIX-QL | NASH-QL | shapiro_wilk | 2.05696e-06 | 64203 |
| run_157.csv | EigenMIX-QL | HetUp-QL | shapiro_wilk | 2.05696e-06 | 50176.1 |
| run_080.csv | EigenMIX-QL | EAC-TD3 | shapiro_wilk | 2.059e-06 | 67703.1 |

## Skipped Files

No files were skipped.

## Caveats

- Statistical significance does not imply practical importance.
- Results with small sample sizes should be interpreted cautiously.
- Chi-square was skipped for continuous metrics.
