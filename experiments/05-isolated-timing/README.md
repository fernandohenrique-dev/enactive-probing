# Stage 5 · Isolated timing changes

## Design set before the run

- Replay seeds 2000–2511 for 120 ticks per episode. Preserve bait sites and types, the full spatial noise field, and all policy settings. Compare Reactive + M4 with the same thirteen fixed-dwell timers in both conditions.
- **Nutrient delay only.** Add three contact ticks to first nutrient payouts (3–9 becomes 6–12). The higher trap damage rate still starts on contact ticks 5–8.
- **Earlier trap damage only.** Bring the higher trap damage rate forward by two contact ticks (5–8 becomes 3–6). First nutrient payouts remain on contact ticks 3–9.
- In each condition, compare M4 minus the timer within each seed on trap ticks and early nutrient departures per 100 ticks started alive, including the fatal tick, and give every seed equal weight. Report every timer. The descriptive cross-condition comparison puts M4's two rates, mean time alive, collapses, and nutrient payouts alongside the original timing and the joint shift.
- Compute pointwise 95% percentile intervals with 10,000 bootstrap resamples of whole seed pairs, identical across settings and outcomes. Use analysis seed 72045 and linear percentile interpolation. The experiment reuses the same seed set and one arena family.

## M4 across timing conditions

| Timing | Trap ticks per 100 alive | Early departures per 100 alive | Mean ticks alive | Collapses | Nutrient payouts |
| --- | ---: | ---: | ---: | ---: | ---: |
| Original timing (Stage 3) | 23.20 | 2.02 | 119.37 | 43 | 4,320 |
| Nutrient delay only | 22.87 | 3.99 | 115.28 | 288 | 1,010 |
| Earlier trap damage only | 19.25 | 2.11 | 118.57 | 49 | 4,320 |
| Both shifts (Stage 4) | 19.19 | 4.16 | 110.24 | 333 | 1,010 |

## Nutrient delay only

Against original timing, M4 changed by **-0.34 (-0.48 to -0.19)** trap ticks and **+1.97 (+1.85 to +2.10)** early departures per 100 ticks alive. Parentheses show paired pointwise 95% intervals.

| Fixed dwell | Timer trap ticks per 100 alive | Timer early departures per 100 alive | Timer mean ticks alive | Timer collapses | Timer nutrient payouts | Δ trap ticks, M4 − timer (95% interval) | Δ early departures, M4 − timer (95% interval) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 7.40 | 7.60 | 120.00 | 0 | 0 | +15.47 (+15.25 to +15.70) | -3.61 (-3.73 to -3.50) |
| 2 | 11.96 | 6.73 | 120.00 | 0 | 0 | +10.90 (+10.68 to +11.13) | -2.74 (-2.84 to -2.64) |
| 3 | 16.11 | 5.87 | 120.00 | 0 | 0 | +6.76 (+6.59 to +6.92) | -1.88 (-1.98 to -1.79) |
| 4 | 19.03 | 5.45 | 120.00 | 0 | 0 | +3.84 (+3.63 to +4.04) | -1.46 (-1.55 to -1.36) |
| 5 | 21.90 | 4.93 | 117.10 | 231 | 0 | +0.97 (+0.76 to +1.17) | -0.94 (-1.03 to -0.85) |
| 6 | 23.89 | 3.99 | 110.45 | 365 | 290 | -1.02 (-1.23 to -0.82) | +0.01 (-0.04 to +0.06) |
| 7 | 27.05 | 3.14 | 103.56 | 395 | 754 | -4.18 (-4.65 to -3.73) | +0.85 (+0.75 to +0.96) |
| 8 | 29.75 | 2.47 | 97.71 | 384 | 1,275 | -6.88 (-7.58 to -6.21) | +1.52 (+1.40 to +1.65) |
| 9 | 32.02 | 1.94 | 94.83 | 421 | 1,802 | -9.15 (-9.92 to -8.40) | +2.05 (+1.92 to +2.18) |
| 10 | 33.72 | 1.31 | 94.17 | 393 | 2,401 | -10.85 (-11.72 to -10.01) | +2.68 (+2.57 to +2.80) |
| 11 | 35.63 | 0.71 | 93.64 | 387 | 3,033 | -12.76 (-13.70 to -11.86) | +3.29 (+3.18 to +3.38) |
| 12 | 37.16 | 0.28 | 93.10 | 376 | 3,593 | -14.29 (-15.29 to -13.33) | +3.71 (+3.62 to +3.80) |
| 13 | 39.64 | 0.17 | 90.48 | 387 | 3,836 | -16.78 (-17.91 to -15.66) | +3.82 (+3.72 to +3.91) |

## Earlier trap damage only

Against original timing, M4 changed by **-3.96 (-4.16 to -3.75)** trap ticks and **+0.09 (+0.07 to +0.11)** early departures per 100 ticks alive. Parentheses show paired pointwise 95% intervals.

| Fixed dwell | Timer trap ticks per 100 alive | Timer early departures per 100 alive | Timer mean ticks alive | Timer collapses | Timer nutrient payouts | Δ trap ticks, M4 − timer (95% interval) | Δ early departures, M4 − timer (95% interval) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 7.40 | 7.60 | 120.00 | 0 | 0 | +11.85 (+11.58 to +12.12) | -5.50 (-5.65 to -5.35) |
| 2 | 11.96 | 6.73 | 120.00 | 0 | 0 | +7.28 (+7.01 to +7.56) | -4.62 (-4.76 to -4.49) |
| 3 | 16.13 | 5.21 | 119.48 | 98 | 417 | +3.12 (+2.88 to +3.36) | -3.10 (-3.23 to -2.97) |
| 4 | 19.05 | 4.15 | 115.65 | 220 | 1,146 | +0.20 (-0.05 to +0.45) | -2.05 (-2.17 to -1.93) |
| 5 | 22.17 | 3.17 | 111.02 | 240 | 1,901 | -2.92 (-3.28 to -2.59) | -1.06 (-1.16 to -0.96) |
| 6 | 25.64 | 2.42 | 104.97 | 280 | 2,436 | -6.40 (-6.96 to -5.87) | -0.32 (-0.39 to -0.24) |
| 7 | 28.71 | 1.61 | 101.23 | 302 | 3,039 | -9.46 (-10.13 to -8.81) | +0.49 (+0.38 to +0.61) |
| 8 | 31.45 | 0.84 | 99.17 | 296 | 3,693 | -12.21 (-12.95 to -11.48) | +1.27 (+1.15 to +1.39) |
| 9 | 34.44 | 0.33 | 97.13 | 324 | 4,231 | -15.19 (-16.01 to -14.39) | +1.78 (+1.66 to +1.90) |
| 10 | 36.99 | 0.23 | 92.86 | 372 | 4,358 | -17.75 (-18.60 to -16.91) | +1.87 (+1.76 to +1.99) |
| 11 | 39.30 | 0.15 | 89.41 | 424 | 4,430 | -20.06 (-20.95 to -19.19) | +1.96 (+1.84 to +2.08) |
| 12 | 42.25 | 0.05 | 85.30 | 458 | 4,306 | -23.00 (-24.12 to -21.92) | +2.06 (+1.94 to +2.18) |
| 13 | 44.41 | 0.00 | 82.09 | 484 | 4,200 | -25.16 (-26.43 to -23.95) | +2.11 (+1.98 to +2.23) |

## What the two conditions distinguish

The nutrient-only shift accounts for most of the rise in M4 early departures seen under the joint shift. It also produces the same aggregate payout count as the joint shift (1,010 versus 4,320 at original timing). With delayed nutrients, timers of 1–5 ticks spend less time in traps and leave more nutrients early than M4. Timers of 7–13 show the reverse. Against six ticks, M4 spends less time in traps and the interval for the early-departure difference crosses zero.

The trap-only shift accounts for most of the drop in M4 trap exposure under the joint shift. M4 lowers both rates against the five- and six-tick timers. Against four ticks, M4 lowers early departures and the interval for the trap difference crosses zero. Timers of 1–3 reduce trap exposure further at the cost of more early departures. Timers of 7–13 have higher trap exposure and fewer early departures.

Across both isolated conditions, no tested timer has lower observed means on both rates than M4. The six-tick comparison illustrates how the balance moves. M4 lowers both rates with earlier trap damage alone, lowers trap exposure with an inconclusive departure difference under nutrient delay alone, and trades lower trap exposure for more early departures when both shifts are applied.

[Nutrient-delay data by timer and seed](nutrient-delay.csv) · [Earlier-trap-damage data by timer and seed](earlier-trap-damage.csv).
