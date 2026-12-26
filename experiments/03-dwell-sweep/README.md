# Stage 3 · Fixed-dwell sweep

## Measures defined before the run

- Replay the same 512 seeds (2000–2511) for 120 ticks per episode, using the same arena, bait placements, noise fields, movement rule, M4 policy, and 20-tick avoidance period as Stage 2.
- Test every fixed dwell limit from 1 through 13 consecutive contact ticks. This spans departure before any nutrient can pay, the 3–9 tick range of first payouts, the 5–8 tick range of trap damage acceleration, and the thirteenth tick when even the latest nutrient can finish paying. Six ticks reproduces Stage 2.
- Compare M4 minus fixed dwell within each seed on two outcomes, trap ticks per 100 ticks alive and early nutrient departures per 100 ticks alive. A tick counts as exposure if the agent starts it alive, including the fatal tick. Give each seed the same weight. Also report mean time alive.
- Report the entire grid. Treat both measures as outcomes to minimize. A policy leads on both by observed means when it has lower values on both outcomes. Report opposing differences as a trade-off.
- Use 10,000 bootstrap resamples of whole seed pairs, the same resamples across dwell settings and metrics, analysis seed 72043, and linear interpolation for pointwise 95% percentile intervals. This is a sensitivity analysis on reused seeds.

## Results

Reactive + M4 averaged **23.20 trap ticks** and **2.02 early nutrient departures** per 100 ticks alive, and **119.37 ticks alive**. M4 results matched Stage 2 for every seed and dwell setting.

| Fixed dwell (ticks) | Timer trap ticks per 100 alive | Timer early departures per 100 alive | Timer mean ticks alive | Δ trap ticks, M4 − timer (95% interval) | Δ early departures, M4 − timer (95% interval) |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 7.40 | 7.60 | 120.00 | +15.81 (+15.60 to +16.01) | -5.59 (-5.73 to -5.44) |
| 2 | 11.96 | 6.73 | 120.00 | +11.24 (+11.03 to +11.44) | -4.71 (-4.84 to -4.58) |
| 3 | 16.11 | 5.20 | 120.00 | +7.10 (+6.94 to +7.26) | -3.18 (-3.31 to -3.05) |
| 4 | 19.03 | 4.14 | 120.00 | +4.17 (+3.98 to +4.37) | -2.12 (-2.24 to -2.00) |
| 5 | 21.68 | 3.23 | 119.45 | +1.52 (+1.35 to +1.69) | -1.21 (-1.30 to -1.12) |
| 6 | 23.78 | 2.49 | 118.19 | -0.57 (-0.72 to -0.43) | -0.47 (-0.52 to -0.42) |
| 7 | 26.75 | 1.68 | 115.83 | -3.55 (-3.97 to -3.16) | +0.34 (+0.24 to +0.44) |
| 8 | 29.55 | 0.89 | 112.75 | -6.35 (-6.97 to -5.75) | +1.13 (+1.01 to +1.24) |
| 9 | 32.70 | 0.33 | 110.43 | -9.49 (-10.15 to -8.85) | +1.69 (+1.57 to +1.81) |
| 10 | 35.85 | 0.21 | 105.78 | -12.64 (-13.40 to -11.88) | +1.81 (+1.69 to +1.92) |
| 11 | 38.79 | 0.15 | 101.31 | -15.58 (-16.40 to -14.76) | +1.87 (+1.75 to +1.99) |
| 12 | 41.41 | 0.06 | 95.71 | -18.20 (-19.03 to -17.39) | +1.96 (+1.84 to +2.08) |
| 13 | 43.89 | 0.00 | 91.13 | -20.68 (-21.62 to -19.78) | +2.02 (+1.90 to +2.14) |

M4 had lower rates on both outcomes only against the six-tick timer. Timers of 1–5 ticks reduced trap exposure further and produced more early nutrient departures. Timers of 7–13 ticks produced fewer early departures and increased trap exposure. Every comparison uses the same seed set and a single arena design.

[Data by dwell setting and seed](pairs.csv).
