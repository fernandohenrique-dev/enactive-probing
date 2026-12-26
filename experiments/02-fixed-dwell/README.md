# Stage 2 · Fixed dwell versus damage evidence

The isolated comparison is Reactive with a six-tick dwell limit versus Reactive + M4. Both use the same Reactive movement rule and the same 20-tick avoidance after disengaging. The fixed-dwell policy leaves at the first decision after six consecutive contact ticks, including when a nutrient is already paying. M4 continues to use observed net energy change and its existing 12-unit evidence threshold. Six ticks is defined before this run because six ticks of the shared initial two-unit loss reach that threshold. No dwell times are fitted or swept.

## Measures defined before the run

- Replay the 512 Stage 1 seeds, 2000–2511, for 120 ticks per episode. This reuses the exact arena layouts and noise fields from Stage 1. Compare the two policies within each seed.
- The primary outcome is trap ticks per 100 ticks started alive, including the fatal tick. The cost is early nutrient departures per 100 ticks started alive. Subtract fixed dwell from M4 within each seed and give each pair equal weight.
- Report uncensored nutrient encounter counts, nutrient payouts, survival, and raw trap ticks to help interpret the rates. Rerun each pair up to its shorter time alive to check whether the trap result persists over the same number of ticks. This is a sensitivity check conditioned on when the first agent in a pair dies.
- Compute exploratory 95% percentile intervals from 10,000 resamples of whole pairs. Use analysis seed 72042, the same resamples across metrics, and linear interpolation for percentiles.

## Results

| Metric per seed | Fixed-dwell Reactive | Reactive + M4 | Difference, M4 − fixed dwell | 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Trap ticks per 100 ticks alive | 23.78 | 23.20 | -0.57 | -0.72 to -0.43 |
| Early nutrient departures per 100 ticks alive | 2.49 | 2.02 | -0.47 | -0.52 to -0.42 |
| Ticks alive | 118.19 | 119.37 | +1.18 | +0.83 to +1.58 |
| Total trap ticks | 28.07 | 27.70 | -0.37 | -0.52 to -0.22 |
| Trap ticks per 100 matched-window ticks | 23.78 | 23.22 | -0.56 | -0.68 to -0.44 |

M4 had lower trap exposure in 254 pairs, equal exposure in 156, and higher exposure in 102.

| Count | Fixed-dwell Reactive | Reactive + M4 |
| --- | ---: | ---: |
| Collapses | 72 | 43 |
| Nutrient encounters | 2,878 | 2,152 |
| Censored nutrient encounters | 97 | 63 |
| Early departures | 1,493 | 1,225 |
| Nutrient payouts | 2,790 | 4,320 |

M4 had fewer early departures per 100 ticks alive and encountered fewer nutrients. Among resolved encounters, it left early in 1,225 of 2,089 (58.64%), compared with 1,493 of 2,781 (53.69%) for fixed dwell. These denominators describe the encounters produced by each policy’s trajectory.

[Full-horizon data by seed](pairs.csv) · [Matched-window data by seed](matched-window.csv)
