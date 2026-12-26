# Stage 1 · Delayed bait

This exploratory run used the first Rust arena and policies, with 120 ticks per episode and 512 pairs of consecutive seeds from 2000 through 2511. The eight pilot seeds were excluded. Both agents in each pair shared the same arena and noise field.

## Measures defined before the run

- **Primary outcome.** Trap ticks per 100 ticks started alive, including the fatal tick. The difference is Reactive + M4 minus Reactive within each seed. The run summary gives each seed equal weight.
- **Cost.** Early nutrient departures per 100 ticks started alive, with equal weight per seed. The report also gives the raw fraction of early departures among resolved encounters. An encounter cut short by collapse or the episode horizon before the first payout is censored.
- **Survival.** Mean number of ticks started alive and total collapses for each policy. Raw trap ticks accompany the time-normalized metric.
- **Matched window.** As a sensitivity check, each pair was rerun with a horizon equal to its shorter time alive, using the same arena and the same prefix of the noise field. This comparison is conditioned on when the first agent in each pair died.
- **Uncertainty.** Exploratory 95% percentile intervals use 10,000 resamples of complete pairs. The analysis used random seed 72041, the same resamples across metrics, and linear interpolation for the percentiles. These intervals describe variation within the current simulation design.

## Results

| Metric per seed | Reactive | Reactive + M4 | Difference, M4 − Reactive | 95% interval |
| --- | ---: | ---: | ---: | ---: |
| Trap ticks per 100 ticks alive | 70.21 | 23.20 | -47.01 | -48.60 to -45.39 |
| Early nutrient departures per 100 ticks alive | 0.00 | 2.02 | 2.02 | 1.90 to 2.14 |
| Ticks alive | 44.27 | 119.37 | 75.11 | 73.35 to 76.82 |
| Total trap ticks | 27.32 | 27.70 | 0.38 | -0.02 to 0.80 |
| Trap ticks in the matched window | 27.32 | 9.77 | -17.54 | -17.95 to -17.12 |
| Trap ticks per 100 matched-window ticks | 70.21 | 24.84 | -45.37 | -46.73 to -43.94 |

On the primary metric, M4 had lower trap exposure in all 512 pairs.

| Count | Reactive | Reactive + M4 |
| --- | ---: | ---: |
| Collapses | 512 | 43 |
| Nutrient encounters | 425 | 2,152 |
| Censored nutrient encounters | 0 | 63 |
| Early departures | 0 | 1,225 |
| Nutrient payouts | 2,125 | 4,320 |

Among resolved nutrient encounters, Reactive departed early in 0 of 425 encounters and Reactive + M4 departed early in 1,225 of 2,089 encounters (58.64%). Each policy’s path and survival time affect which encounters it has.

[Full-horizon data by seed](pairs.csv) · [Matched-window data by seed](matched-window.csv)
