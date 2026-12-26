# Stage 6 · Four timing conditions on new seeds

## Design set before the run

- Use 512 consecutive seeds from 3000 through 3511, disjoint from the pilot and Stage 1–5 analysis seeds. Run 120 ticks per episode. The timing conditions are original timing, a three-tick nutrient delay, a two-tick advance in the onset of higher trap damage, and both changes together.
- Within each seed, preserve the bait layout, bait types, and full spatial noise field across the four conditions. Compare Reactive + M4 with every fixed dwell limit from 1 through 13 ticks under each condition. Preserve the existing movement, evidence threshold, avoidance window, and timer behavior.
- The outcomes are trap ticks and early nutrient departures per 100 ticks started alive, including the fatal tick. Calculate rates per episode and paired differences as M4 minus the timer within each seed. Give every seed equal weight. Report mean ticks alive, collapses, and payouts as context.
- Report the complete grid. Check whether any timer has lower observed means on both outcomes. Flag M4 comparisons with both pointwise intervals wholly below zero. Compare the isolated timing effects with original timing, alongside the previously reported patterns. A new seed set tests reproducibility within the same arena family.
- Use 10,000 bootstrap resamples of complete seeds, with the same resamples across timing conditions, timers, and metrics. Use analysis seed 72046 and linear percentile interpolation for pointwise 95% intervals.

## M4 across timing conditions

| Timing | Trap ticks per 100 alive | Early departures per 100 alive | Mean ticks alive | Collapses | Nutrient payouts |
| --- | ---: | ---: | ---: | ---: | ---: |
| Original timing | 23.16 | 1.95 | 119.51 | 30 | 4,420 |
| Nutrient delay only | 22.88 | 3.92 | 115.23 | 285 | 1,065 |
| Earlier trap damage only | 19.25 | 2.05 | 119.00 | 34 | 4,420 |
| Both shifts | 19.04 | 4.12 | 110.61 | 328 | 1,065 |

### Change from original timing for M4

| Timing | Δ trap ticks per 100 alive (95% interval) | Δ early departures per 100 alive (95% interval) |
| --- | ---: | ---: |
| Nutrient delay only | -0.28 (-0.43 to -0.13) | +1.97 (+1.84 to +2.09) |
| Earlier trap damage only | -3.91 (-4.10 to -3.72) | +0.10 (+0.07 to +0.12) |
| Both shifts | -4.11 (-4.31 to -3.92) | +2.16 (+2.04 to +2.29) |

## Original timing

| Fixed dwell | Timer trap ticks per 100 alive | Timer early departures per 100 alive | Timer mean ticks alive | Timer collapses | Timer nutrient payouts | Δ trap ticks, M4 − timer (95% interval) | Δ early departures, M4 − timer (95% interval) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 7.47 | 7.53 | 120.00 | 0 | 0 | +15.68 (+15.48 to +15.90) | -5.57 (-5.72 to -5.43) |
| 2 | 12.06 | 6.65 | 120.00 | 0 | 0 | +11.10 (+10.90 to +11.31) | -4.69 (-4.82 to -4.56) |
| 3 | 16.07 | 5.17 | 120.00 | 0 | 437 | +7.08 (+6.93 to +7.25) | -3.22 (-3.35 to -3.08) |
| 4 | 18.98 | 4.15 | 120.00 | 0 | 1,153 | +4.18 (+3.98 to +4.37) | -2.19 (-2.31 to -2.08) |
| 5 | 21.57 | 3.19 | 119.33 | 52 | 2,025 | +1.58 (+1.42 to +1.75) | -1.23 (-1.33 to -1.14) |
| 6 | 23.80 | 2.38 | 118.20 | 73 | 2,846 | -0.65 (-0.81 to -0.49) | -0.43 (-0.48 to -0.37) |
| 7 | 26.91 | 1.64 | 115.28 | 96 | 3,550 | -3.75 (-4.18 to -3.34) | +0.31 (+0.22 to +0.41) |
| 8 | 29.77 | 0.93 | 111.80 | 125 | 4,252 | -6.61 (-7.24 to -6.00) | +1.03 (+0.91 to +1.14) |
| 9 | 33.01 | 0.32 | 109.37 | 154 | 4,941 | -9.85 (-10.53 to -9.19) | +1.63 (+1.52 to +1.74) |
| 10 | 35.97 | 0.22 | 105.07 | 210 | 5,041 | -12.82 (-13.61 to -12.06) | +1.73 (+1.62 to +1.84) |
| 11 | 39.12 | 0.14 | 99.53 | 291 | 4,814 | -15.97 (-16.83 to -15.12) | +1.82 (+1.70 to +1.93) |
| 12 | 41.80 | 0.07 | 93.88 | 358 | 4,515 | -18.64 (-19.47 to -17.82) | +1.88 (+1.77 to +1.99) |
| 13 | 44.33 | 0.00 | 89.80 | 396 | 4,345 | -21.17 (-22.10 to -20.25) | +1.95 (+1.84 to +2.07) |

## Nutrient delay only

| Fixed dwell | Timer trap ticks per 100 alive | Timer early departures per 100 alive | Timer mean ticks alive | Timer collapses | Timer nutrient payouts | Δ trap ticks, M4 − timer (95% interval) | Δ early departures, M4 − timer (95% interval) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 7.47 | 7.53 | 120.00 | 0 | 0 | +15.41 (+15.18 to +15.64) | -3.61 (-3.72 to -3.49) |
| 2 | 12.06 | 6.65 | 120.00 | 0 | 0 | +10.82 (+10.60 to +11.05) | -2.72 (-2.83 to -2.62) |
| 3 | 16.07 | 5.88 | 120.00 | 0 | 0 | +6.81 (+6.64 to +6.97) | -1.96 (-2.05 to -1.87) |
| 4 | 18.98 | 5.44 | 120.00 | 0 | 0 | +3.90 (+3.68 to +4.11) | -1.52 (-1.61 to -1.43) |
| 5 | 21.75 | 4.92 | 117.20 | 233 | 0 | +1.13 (+0.92 to +1.34) | -1.00 (-1.09 to -0.92) |
| 6 | 23.95 | 3.93 | 110.46 | 362 | 308 | -1.07 (-1.28 to -0.88) | -0.01 (-0.06 to +0.04) |
| 7 | 27.18 | 3.09 | 102.71 | 391 | 739 | -4.30 (-4.76 to -3.85) | +0.83 (+0.73 to +0.93) |
| 8 | 30.09 | 2.38 | 96.28 | 393 | 1,234 | -7.21 (-7.89 to -6.54) | +1.54 (+1.41 to +1.67) |
| 9 | 32.46 | 1.82 | 94.16 | 420 | 1,805 | -9.58 (-10.34 to -8.84) | +2.10 (+1.97 to +2.23) |
| 10 | 34.18 | 1.27 | 93.02 | 410 | 2,334 | -11.30 (-12.17 to -10.45) | +2.65 (+2.53 to +2.77) |
| 11 | 36.08 | 0.76 | 92.41 | 408 | 2,885 | -13.20 (-14.15 to -12.29) | +3.16 (+3.06 to +3.27) |
| 12 | 37.89 | 0.27 | 91.67 | 394 | 3,430 | -15.01 (-15.99 to -14.03) | +3.65 (+3.56 to +3.74) |
| 13 | 40.35 | 0.16 | 89.52 | 395 | 3,713 | -17.47 (-18.59 to -16.35) | +3.76 (+3.68 to +3.85) |

## Earlier trap damage only

| Fixed dwell | Timer trap ticks per 100 alive | Timer early departures per 100 alive | Timer mean ticks alive | Timer collapses | Timer nutrient payouts | Δ trap ticks, M4 − timer (95% interval) | Δ early departures, M4 − timer (95% interval) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 7.47 | 7.53 | 120.00 | 0 | 0 | +11.77 (+11.50 to +12.05) | -5.47 (-5.62 to -5.33) |
| 2 | 12.06 | 6.65 | 120.00 | 0 | 0 | +7.19 (+6.92 to +7.46) | -4.59 (-4.73 to -4.46) |
| 3 | 16.11 | 5.17 | 119.44 | 105 | 437 | +3.14 (+2.90 to +3.38) | -3.12 (-3.25 to -2.98) |
| 4 | 19.06 | 4.14 | 115.73 | 222 | 1,150 | +0.19 (-0.06 to +0.43) | -2.09 (-2.20 to -1.97) |
| 5 | 22.32 | 3.11 | 110.52 | 230 | 1,913 | -3.08 (-3.42 to -2.75) | -1.06 (-1.17 to -0.95) |
| 6 | 25.76 | 2.27 | 104.76 | 273 | 2,475 | -6.51 (-7.08 to -5.97) | -0.22 (-0.30 to -0.14) |
| 7 | 28.91 | 1.58 | 100.75 | 301 | 3,035 | -9.67 (-10.34 to -8.99) | +0.47 (+0.36 to +0.58) |
| 8 | 31.47 | 0.91 | 97.80 | 314 | 3,547 | -12.22 (-12.93 to -11.52) | +1.14 (+1.01 to +1.26) |
| 9 | 34.69 | 0.33 | 95.53 | 344 | 4,063 | -15.45 (-16.27 to -14.63) | +1.72 (+1.60 to +1.83) |
| 10 | 37.29 | 0.24 | 91.33 | 376 | 4,218 | -18.05 (-18.90 to -17.18) | +1.81 (+1.70 to +1.92) |
| 11 | 39.77 | 0.12 | 87.66 | 421 | 4,233 | -20.52 (-21.44 to -19.62) | +1.93 (+1.81 to +2.04) |
| 12 | 42.48 | 0.05 | 83.81 | 452 | 4,113 | -23.24 (-24.33 to -22.15) | +2.01 (+1.88 to +2.12) |
| 13 | 44.56 | 0.00 | 81.31 | 480 | 4,085 | -25.31 (-26.57 to -24.10) | +2.05 (+1.93 to +2.17) |

## Both shifts

| Fixed dwell | Timer trap ticks per 100 alive | Timer early departures per 100 alive | Timer mean ticks alive | Timer collapses | Timer nutrient payouts | Δ trap ticks, M4 − timer (95% interval) | Δ early departures, M4 − timer (95% interval) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 7.47 | 7.53 | 120.00 | 0 | 0 | +11.57 (+11.30 to +11.83) | -3.41 (-3.53 to -3.29) |
| 2 | 12.06 | 6.65 | 120.00 | 0 | 0 | +6.98 (+6.73 to +7.24) | -2.53 (-2.64 to -2.42) |
| 3 | 16.11 | 5.88 | 119.18 | 151 | 0 | +2.93 (+2.70 to +3.16) | -1.77 (-1.87 to -1.67) |
| 4 | 19.13 | 5.41 | 110.70 | 417 | 0 | -0.09 (-0.33 to +0.16) | -1.29 (-1.39 to -1.20) |
| 5 | 22.64 | 4.70 | 96.39 | 499 | 0 | -3.60 (-3.97 to -3.22) | -0.58 (-0.70 to -0.46) |
| 6 | 26.19 | 3.70 | 85.70 | 507 | 224 | -7.15 (-7.72 to -6.58) | +0.42 (+0.31 to +0.53) |
| 7 | 28.61 | 3.06 | 81.50 | 496 | 590 | -9.57 (-10.31 to -8.83) | +1.05 (+0.92 to +1.19) |
| 8 | 30.28 | 2.43 | 81.13 | 488 | 1,097 | -11.24 (-12.03 to -10.45) | +1.69 (+1.55 to +1.84) |
| 9 | 31.89 | 1.88 | 81.46 | 485 | 1,617 | -12.85 (-13.79 to -11.92) | +2.23 (+2.09 to +2.38) |
| 10 | 33.73 | 1.30 | 81.67 | 470 | 2,160 | -14.69 (-15.65 to -13.72) | +2.82 (+2.69 to +2.94) |
| 11 | 36.18 | 0.71 | 81.37 | 468 | 2,672 | -17.14 (-18.17 to -16.09) | +3.41 (+3.30 to +3.53) |
| 12 | 39.18 | 0.21 | 80.79 | 449 | 3,141 | -20.14 (-21.39 to -18.88) | +3.91 (+3.81 to +4.00) |
| 13 | 41.49 | 0.16 | 80.49 | 457 | 3,506 | -22.45 (-23.88 to -21.05) | +3.96 (+3.86 to +4.05) |

## Across the timer grid

| Timing | M4 lower on both observed means | Both M4 intervals wholly below zero | Timer lower on both observed means |
| --- | --- | --- | --- |
| Original timing | 6 | 6 | None |
| Nutrient delay only | 6 | None | None |
| Earlier trap damage only | 5 / 6 | 5 / 6 | None |
| Both shifts | 4 / 5 | 5 | None |

All values in the last table are fixed dwell limits in contact ticks. Intervals are pointwise.

The archived Stage 3–5 condition-by-timer data were reproduced exactly with the Stage 6 runner on seeds 2000–2511. These verification records are excluded from the Stage 6 analysis.

## What carried over to the new seeds

Nutrient delay chiefly increased M4's early departures. Earlier trap damage chiefly reduced its trap exposure. The six-tick control again distinguished the timing conditions. M4 lowered both rates under original timing and earlier trap damage alone. It lowered trap exposure with an inconclusive departure difference under nutrient delay alone. With both shifts it lowered trap exposure at the cost of more early departures. Against five ticks with both shifts, M4 lowered both rates, as it did on the earlier seed set.

Across the four conditions, no tested timer had lower observed means on both rates than M4. This result uses 512 seeds within the same simulated arena family. It supports repeatability under the seed change. The intervals are pointwise across the reported grid.

[New-seed data by condition, timer, and seed](pairs.csv).
