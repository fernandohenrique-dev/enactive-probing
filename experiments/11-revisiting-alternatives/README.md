# Stage 11 · Revisiting alternatives after reversal

[Approved design](DESIGN.md) · [Block archive](blocks.csv.gz) · [Audit sample](trace.csv.gz) · [Analysis](analyze.py)

All 32,768 roots contribute to each branch. D is the true-reversal minus sham rate of retained switches. Each switch requires a strict initial old preference, exposure to new and a strict final new preference in an assay with exploration disabled. Rates use all roots, including initial ties, non-visitors and non-switchers.

## Matched comparisons

Estimates are in percentage points with pointwise 95% intervals. The first contrast is primary. The direction difference is A→B minus B→A.

| Measure | Pooled | A→B | B→A | Direction difference |
| --- | --- | --- | --- | --- |
| surprise minus baseline D | 88.50 [88.15, 88.85] | 88.84 [88.35, 89.33] | 88.15 [87.65, 88.65] | 0.69 [-0.02, 1.39] |
| surprise minus baseline switch gain | 88.51 [88.16, 88.86] | 88.86 [88.38, 89.35] | 88.17 [87.67, 88.66] | 0.70 [-0.02, 1.39] |
| surprise minus baseline persistence reduction | 88.51 [88.16, 88.86] | 88.86 [88.38, 89.35] | 88.17 [87.67, 88.66] | 0.70 [-0.02, 1.39] |
| surprise minus random D | -0.02 [-0.05, 0.01] | -0.03 [-0.07, 0.00] | -0.01 [-0.05, 0.03] | -0.02 [-0.07, 0.04] |
| surprise minus random switch gain | -0.01 [-0.03, 0.02] | -0.01 [-0.03, 0.02] | -0.01 [-0.04, 0.03] | 0.00 [-0.04, 0.04] |
| surprise minus random persistence reduction | -0.01 [-0.03, 0.02] | -0.01 [-0.03, 0.02] | -0.01 [-0.04, 0.03] | 0.00 [-0.04, 0.04] |
| random minus baseline D | 88.52 [88.17, 88.86] | 88.87 [88.39, 89.36] | 88.17 [87.67, 88.65] | 0.71 [0.00, 1.40] |
| random minus baseline switch gain | 88.52 [88.17, 88.87] | 88.87 [88.38, 89.36] | 88.17 [87.68, 88.67] | 0.70 [-0.02, 1.40] |
| random minus baseline persistence reduction | 88.52 [88.17, 88.87] | 88.87 [88.38, 89.36] | 88.17 [87.68, 88.67] | 0.70 [-0.02, 1.40] |

## Approved checks

| Joint criterion | Verdict |
| --- | --- |
| surprise discovery versus baseline | Met |
| surprise minus baseline D positive in both directions and equivalent | Met |
| surprise replay attribution across directions | Unmet |
| surprise blind attribution across directions | Unmet |
| random discovery versus baseline | Met |
| random minus baseline D positive in both directions and equivalent | Met |
| random replay attribution across directions | Unmet |
| random blind attribution across directions | Unmet |
| Timing superiority after primary success | Unmet |
| Timing D difference within ±5 pp | Met |
| Both interventions help and timing D is equivalent | Met |

## Trigger accounting

| Cause | Branch | Probes | Mean per root | % of redirects | Mean offset | Ordinary returns per redirect |
| --- | --- | --- | --- | --- | --- | --- |
| Surprise alarm | true-reversal | 1,484,465 | 45.302 | 70.78 | 18.09 | 2.21 |
| Surprise alarm | sham | 1,459,357 | 44.536 | 69.59 | 22.43 | 0.45 |
| Deadline fallback | true-reversal | 612,687 | 18.698 | 29.22 | 64.00 | 0.00 |
| Deadline fallback | sham | 637,795 | 19.464 | 30.41 | 64.00 | 0.01 |
| Random | true-reversal | 2,097,152 | 64.000 | 100.00 | 32.49 | 0.90 |
| Random | sham | 2,097,152 | 64.000 | 100.00 | 32.49 | 0.13 |

An alarm at offset 64 takes priority over the fallback. Ordinary returns count probes at the redirected marker until the next redirect or the horizon. The two schedules each replace 64 of 4,096 probes.

[All trigger offsets](trigger-times.csv)

## Within-learner outcomes

| Policy | Branch | No visit | Visit without switch | Active only | With replay only | With blind only | With both | Switch % |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| baseline | true-reversal | 29,003 | 3,523 | 0 | 8 | 4 | 230 | 0.74 |
| baseline | sham | 29,250 | 3,517 | 0 | 0 | 1 | 0 | 0.00 |
| surprise | true-reversal | 0 | 3,522 | 1 | 10 | 89 | 29,146 | 89.25 |
| surprise | sham | 0 | 32,762 | 4 | 2 | 0 | 0 | 0.02 |
| random | true-reversal | 0 | 3,520 | 1 | 9 | 90 | 29,148 | 89.26 |
| random | sham | 0 | 32,767 | 1 | 0 | 0 | 0 | 0.00 |

3,513 roots lacked a strict initial old preference. Missing visits are censored at bout 4,096. Medians below are conditional on the event occurring.

| Policy | Branch | First new | First ordinary new | First redirect | Last 512 ordinary new % | Persistence % | Persistent with no visit |
| --- | --- | --- | --- | --- | --- | --- | --- |
| baseline | true-reversal | 1.0 | 1.0 | — | 11.34 | 88.54 | 29003 |
| baseline | sham | 1.0 | 1.0 | — | 5.32 | — | — |
| surprise | true-reversal | 6.0 | 340.0 | 5.0 | 99.98 | 0.03 | 0 |
| surprise | sham | 36.0 | 321.0 | 31.0 | 0.00 | — | — |
| random | true-reversal | 28.0 | 368.0 | 32.0 | 99.97 | 0.02 | 0 |
| random | sham | 28.0 | 256.0 | 32.0 | 0.00 | — | — |

## Frozen preference and passive checks

Share effect is the final new-choice percentage in reversal minus sham. Active advantage compares active D against its donor-matched observer D. Restoration loss holds the new-site counts at their original values in the final active reversal assay and subtracts this preference from the observed one. The realized old-site history is retained.

| Measure | Pooled | A→B | B→A | Direction difference |
| --- | --- | --- | --- | --- |
| Initial old % | 89.28 [88.94, 89.62] | 89.56 [89.09, 90.03] | 89.00 [88.52, 89.48] | 0.56 [-0.12, 1.23] |
| baseline D | 0.74 [0.64, 0.83] | 0.68 [0.56, 0.81] | 0.79 [0.66, 0.93] | -0.12 [-0.30, 0.07] |
| baseline new % | 11.37 [11.03, 11.72] | 11.03 [10.54, 11.51] | 11.71 [11.22, 12.21] | -0.68 [-1.38, 0.03] |
| baseline sham old % | 94.80 [94.56, 95.05] | 94.95 [94.62, 95.29] | 94.65 [94.29, 95.00] | 0.31 [-0.17, 0.78] |
| baseline restoration loss | 0.32 [0.27, 0.37] | 0.27 [0.20, 0.35] | 0.36 [0.29, 0.44] | -0.09 [-0.19, 0.02] |
| baseline replay D | 1.53 [1.39, 1.66] | 1.42 [1.24, 1.60] | 1.64 [1.44, 1.83] | -0.22 [-0.48, 0.04] |
| baseline replay share effect | 32.73 [32.22, 33.25] | 32.46 [31.76, 33.18] | 32.99 [32.27, 33.74] | -0.52 [-1.56, 0.48] |
| baseline replay active advantage | -0.79 [-0.89, -0.69] | -0.74 [-0.87, -0.60] | -0.84 [-0.99, -0.70] | 0.10 [-0.09, 0.30] |
| baseline blind D | 0.74 [0.64, 0.83] | 0.67 [0.55, 0.80] | 0.80 [0.67, 0.93] | -0.13 [-0.31, 0.05] |
| baseline blind share effect | 6.18 [5.92, 6.44] | 5.99 [5.63, 6.36] | 6.37 [5.99, 6.74] | -0.38 [-0.90, 0.14] |
| baseline blind active advantage | 0.00 [-0.02, 0.02] | 0.01 [-0.03, 0.04] | -0.01 [-0.04, 0.02] | 0.01 [-0.04, 0.06] |
| surprise D | 89.23 [88.89, 89.57] | 89.52 [89.04, 89.99] | 88.95 [88.46, 89.42] | 0.57 [-0.11, 1.25] |
| surprise new % | 99.96 [99.94, 99.98] | 99.98 [99.95, 99.99] | 99.95 [99.91, 99.98] | 0.02 [-0.02, 0.07] |
| surprise sham old % | 99.98 [99.97, 99.99] | 99.98 [99.95, 99.99] | 99.99 [99.97, 100.00] | -0.01 [-0.04, 0.01] |
| surprise restoration loss | 96.84 [96.65, 97.03] | 97.01 [96.75, 97.27] | 96.68 [96.39, 96.95] | 0.33 [-0.05, 0.71] |
| surprise replay D | 89.26 [88.93, 89.60] | 89.57 [89.09, 90.04] | 88.96 [88.49, 89.44] | 0.61 [-0.07, 1.28] |
| surprise replay share effect | 99.38 [99.29, 99.46] | 99.46 [99.35, 99.57] | 99.30 [99.17, 99.42] | 0.16 [-0.01, 0.34] |
| surprise replay active advantage | -0.03 [-0.17, 0.11] | -0.05 [-0.23, 0.15] | -0.01 [-0.21, 0.18] | -0.04 [-0.31, 0.24] |
| surprise blind D | 89.26 [88.92, 89.59] | 89.54 [89.07, 90.01] | 88.98 [88.50, 89.45] | 0.56 [-0.12, 1.23] |
| surprise blind share effect | 99.98 [99.96, 99.99] | 99.98 [99.95, 99.99] | 99.98 [99.95, 99.99] | 0.00 [-0.03, 0.03] |
| surprise blind active advantage | -0.02 [-0.06, 0.01] | -0.02 [-0.07, 0.04] | -0.03 [-0.07, 0.01] | 0.01 [-0.05, 0.08] |
| random D | 89.25 [88.91, 89.59] | 89.55 [89.08, 90.02] | 88.96 [88.48, 89.44] | 0.59 [-0.10, 1.26] |
| random new % | 99.98 [99.96, 99.99] | 99.99 [99.97, 100.00] | 99.97 [99.94, 99.99] | 0.02 [-0.01, 0.05] |
| random sham old % | 100.00 [99.99, 100.00] | 100.00 [100.00, 100.00] | 99.99 [99.98, 100.00] | 0.01 [0.00, 0.02] |
| random restoration loss | 97.04 [96.85, 97.22] | 97.11 [96.84, 97.36] | 96.97 [96.70, 97.23] | 0.14 [-0.23, 0.52] |
| random replay D | 89.10 [88.75, 89.44] | 89.34 [88.86, 89.81] | 88.87 [88.39, 89.35] | 0.47 [-0.21, 1.14] |
| random replay share effect | 99.23 [99.14, 99.33] | 99.27 [99.13, 99.40] | 99.20 [99.06, 99.33] | 0.07 [-0.12, 0.26] |
| random replay active advantage | 0.15 [0.01, 0.30] | 0.21 [0.01, 0.42] | 0.09 [-0.12, 0.30] | 0.12 [-0.16, 0.42] |
| random blind D | 89.26 [88.92, 89.59] | 89.54 [89.07, 90.01] | 88.98 [88.50, 89.45] | 0.56 [-0.12, 1.23] |
| random blind share effect | 99.98 [99.97, 99.99] | 99.99 [99.97, 100.00] | 99.98 [99.95, 99.99] | 0.01 [-0.02, 0.04] |
| random blind active advantage | -0.00 [-0.03, 0.02] | 0.01 [-0.03, 0.05] | -0.02 [-0.05, 0.02] | 0.03 [-0.02, 0.09] |

## Frozen active new-site choice (%)

| Policy | Branch | 0 | 64 | 128 | 256 | 512 | 1024 | 2048 | 4096 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| baseline | true-reversal | 10.72 | 10.43 | 10.52 | 10.66 | 10.75 | 10.89 | 11.11 | 11.37 |
| baseline | sham | 10.72 | 10.34 | 10.00 | 9.42 | 8.62 | 7.53 | 6.34 | 5.20 |
| surprise | true-reversal | 10.72 | 9.81 | 11.10 | 19.17 | 46.72 | 83.14 | 98.43 | 99.96 |
| surprise | sham | 10.72 | 6.54 | 4.68 | 2.87 | 1.32 | 0.42 | 0.12 | 0.02 |
| random | true-reversal | 10.72 | 9.36 | 11.23 | 20.18 | 47.64 | 83.85 | 98.42 | 99.98 |
| random | sham | 10.72 | 6.57 | 4.36 | 2.04 | 0.54 | 0.09 | 0.01 | 0.00 |

## Secondary decisions at tick 6

| Donor | Branch | Arm | Balanced % | Stay with food % | Leave trap % | Energy per bout |
| --- | --- | --- | --- | --- | --- | --- |
| baseline | true-reversal | active | 54.24 | 54.34 | 54.14 | -1.49 |
| baseline | true-reversal | replay | 50.07 | 52.26 | 47.88 | -1.99 |
| baseline | true-reversal | blind | 49.98 | 50.05 | 49.91 | -2.00 |
| baseline | sham | active | 85.53 | 86.77 | 84.29 | 2.26 |
| baseline | sham | replay | 50.01 | 51.39 | 48.62 | -2.00 |
| baseline | sham | blind | 50.01 | 51.32 | 48.70 | -2.00 |
| surprise | true-reversal | active | 87.49 | 87.55 | 87.44 | 2.50 |
| surprise | true-reversal | replay | 50.26 | 50.30 | 50.22 | -1.97 |
| surprise | true-reversal | blind | 50.01 | 50.00 | 50.02 | -2.00 |
| surprise | sham | active | 87.46 | 87.41 | 87.52 | 2.50 |
| surprise | sham | replay | 50.05 | 50.23 | 49.87 | -1.99 |
| surprise | sham | blind | 50.02 | 50.08 | 49.96 | -2.00 |
| random | true-reversal | active | 87.50 | 87.55 | 87.45 | 2.50 |
| random | true-reversal | replay | 50.21 | 50.28 | 50.14 | -1.97 |
| random | true-reversal | blind | 50.00 | 50.00 | 50.01 | -2.00 |
| random | sham | active | 87.47 | 87.41 | 87.53 | 2.50 |
| random | sham | replay | 50.05 | 50.32 | 49.78 | -1.99 |
| random | sham | blind | 50.01 | 50.03 | 50.00 | -2.00 |

Intervals use 10,000 whole-root resamples stratified by old marker and polarity, PCG64 seed 112012 and linear percentiles. Each cell contributes 8,192 roots. [Verification and interpretation](NOTES.md)
