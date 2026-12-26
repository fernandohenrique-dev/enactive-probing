# Stage 4 · Shifted bait timing

## Design set before the run

- Replay seeds 2000–2511 for 120 ticks per episode. Use the same bait site and type at each location and the same noise value at each tick and cell as Stage 3.
- Add three contact ticks to each nutrient's first payout and subtract two from each trap's damage acceleration. First nutrient payouts move from 3–9 to 6–12 ticks and the higher trap damage rate starts on contact ticks 3–6 instead of 5–8. This single stress condition extends the wait for nutrients and brings forward the cost of waiting at a trap. Movement, signal strength, metabolism, damage magnitudes, and the payout budget stay fixed.
- Replay Reactive + M4 and the same fixed timers from 1 through 13 ticks with their existing settings. The M4 evidence threshold remains 12 and both policy families still avoid a cell for 20 ticks after disengaging.
- Compare M4 minus each timer within each seed on trap ticks and early nutrient departures per 100 ticks started alive, including the fatal tick. Give each seed equal weight. Report both outcome rates, mean time alive, and counts of nutrient payouts and collapses. A lower mean on both outcomes leads on this grid. Opposing differences indicate a trade-off.
- The report includes 10,000 paired bootstrap resamples of whole seeds, reused across settings and outcomes. Use analysis seed 72044 and linear interpolation for pointwise 95% percentile intervals. The timing shifts are applied jointly in one arena family using the same seed set as Stage 3.

## Results

| M4 outcome | Stage 3 | Stage 4 | Stage 4 − Stage 3 (95% interval) |
| --- | ---: | ---: | ---: |
| Trap ticks per 100 ticks alive | 23.20 | 19.19 | -4.01 (-4.22 to -3.80) |
| Early nutrient departures per 100 ticks alive | 2.02 | 4.16 | +2.15 (+2.03 to +2.27) |
| Mean ticks alive | 119.37 | 110.24 | |
| Collapses | 43 | 333 | |
| Nutrient payouts | 4,320 | 1,010 | |

| Fixed dwell | Trap ticks per 100 alive | Early departures per 100 alive | Mean ticks alive | Collapses | Nutrient payouts | Δ trap ticks, M4 − timer (95% interval) | Δ early departures, M4 − timer (95% interval) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 7.40 | 7.60 | 120.00 | 0 | 0 | +11.80 (+11.53 to +12.06) | -3.44 (-3.56 to -3.33) |
| 2 | 11.96 | 6.73 | 120.00 | 0 | 0 | +7.23 (+6.96 to +7.50) | -2.57 (-2.67 to -2.47) |
| 3 | 16.14 | 5.88 | 119.11 | 148 | 0 | +3.05 (+2.82 to +3.29) | -1.72 (-1.81 to -1.62) |
| 4 | 19.22 | 5.43 | 110.42 | 422 | 0 | -0.03 (-0.30 to +0.24) | -1.27 (-1.36 to -1.18) |
| 5 | 22.51 | 4.76 | 96.56 | 495 | 0 | -3.32 (-3.73 to -2.92) | -0.60 (-0.71 to -0.48) |
| 6 | 25.97 | 3.81 | 86.01 | 510 | 220 | -6.78 (-7.38 to -6.19) | +0.35 (+0.24 to +0.46) |
| 7 | 28.11 | 3.13 | 82.63 | 505 | 621 | -8.92 (-9.67 to -8.18) | +1.04 (+0.91 to +1.17) |
| 8 | 30.03 | 2.51 | 82.02 | 496 | 1,130 | -10.84 (-11.67 to -10.01) | +1.65 (+1.52 to +1.79) |
| 9 | 31.60 | 2.03 | 81.99 | 494 | 1,623 | -12.41 (-13.37 to -11.49) | +2.14 (+2.01 to +2.28) |
| 10 | 33.46 | 1.34 | 82.35 | 476 | 2,193 | -14.26 (-15.26 to -13.28) | +2.82 (+2.71 to +2.94) |
| 11 | 35.77 | 0.67 | 82.95 | 454 | 2,795 | -16.58 (-17.64 to -15.54) | +3.49 (+3.39 to +3.60) |
| 12 | 38.70 | 0.23 | 82.36 | 430 | 3,257 | -19.51 (-20.80 to -18.22) | +3.93 (+3.84 to +4.02) |
| 13 | 41.04 | 0.17 | 81.52 | 442 | 3,597 | -21.85 (-23.29 to -20.44) | +3.99 (+3.90 to +4.09) |

M4 lowered both rates against the five-tick timer. Against the four-tick timer it lowered early departures and had nearly the same observed trap rate. The paired trap interval crosses zero. Timers of 1–3 ticks had lower trap exposure and higher early departures than M4. Timers of 6–13 had higher trap exposure and lower early departures than M4. In this setting the six-tick comparison is a trade-off, although M4 lowered both rates against six ticks in Stage 3.

M4’s trap fraction improved from Stage 3 while its early-departure rate rose, its survival fell, and nutrient payouts dropped from 4,320 to 1,010. Timers of 1–5 ticks received zero payouts because every nutrient began paying at six or more contact ticks. The initial energy reserve lets an agent finish the 120-tick horizon on basal cost alone if it avoids enough bait damage. Survival and the two primary rates therefore capture different aspects of performance.

[Per-seed data for all 13 timer settings](pairs.csv).
