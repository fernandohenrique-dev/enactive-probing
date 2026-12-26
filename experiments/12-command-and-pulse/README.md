# Stage 12 · Command history and pulse interpretation

[Approved protocol](DESIGN.md) · [Interpretation and verification](NOTES.md) · [Analysis](analyze.py) · [Root summaries](scores.csv.gz) · [Online audit](online.csv.gz) · [Matched audit](matched.csv.gz)

All 32,768 roots contributed to every pooled comparison. The primary endpoint uses the new marker after 4,096 true-reversal bouts, with equal weight per command. Intervals are pointwise 95% paired percentile intervals. Accuracy and pair rates are percentages. Differences and interactions are percentage points.

## Historical and decision-time effects

Historical pairing compares active and shuffled aligned reads. Correct lookup compares active aligned and inverted reads. The interaction subtracts the shuffled lookup gap from the active lookup gap.

At the controlled site, aligned and inverted accuracy sum to 100% by construction. The interaction equals twice the historical contrast before rounding. Interpret the inversion checks as dependent diagnostics.

| Endpoint | Pooled | A→B | B→A | A→B minus B→A |
| --- | --- | --- | --- | --- |
| Historical pairing | 19.89 [19.71, 20.06] | 20.01 [19.75, 20.26] | 19.76 [19.52, 20.02] | 0.24 [-0.10, 0.60] |
| Correct lookup | 55.96 [55.70, 56.21] | 56.13 [55.77, 56.49] | 55.78 [55.42, 56.14] | 0.35 [-0.16, 0.86] |
| Shuffled lookup gap | 16.19 [15.95, 16.41] | 16.12 [15.79, 16.44] | 16.25 [15.94, 16.57] | -0.14 [-0.59, 0.31] |
| Interaction | 39.77 [39.41, 40.13] | 40.01 [39.51, 40.52] | 39.53 [39.04, 40.03] | 0.49 [-0.21, 1.20] |
| Active aligned | 77.98 [77.85, 78.11] | 78.07 [77.89, 78.25] | 77.89 [77.71, 78.07] | 0.17 [-0.08, 0.43] |
| Active inverted | 22.02 [21.89, 22.15] | 21.93 [21.75, 22.11] | 22.11 [21.93, 22.29] | -0.17 [-0.43, 0.08] |
| Shuffled aligned | 58.09 [57.97, 58.21] | 58.06 [57.90, 58.22] | 58.13 [57.97, 58.29] | -0.07 [-0.30, 0.16] |
| Shuffled inverted | 41.91 [41.79, 42.03] | 41.94 [41.78, 42.10] | 41.87 [41.71, 42.03] | 0.07 [-0.16, 0.30] |
| Command 0 | 77.95 [77.76, 78.15] | 78.23 [77.95, 78.50] | 77.68 [77.40, 77.97] | 0.54 [0.15, 0.95] |
| Command 1 | 78.00 [77.81, 78.20] | 77.91 [77.63, 78.18] | 78.10 [77.81, 78.37] | -0.19 [-0.58, 0.21] |
| More sampled | 87.44 [87.35, 87.53] | 87.42 [87.29, 87.55] | 87.47 [87.34, 87.59] | -0.04 [-0.22, 0.13] |
| Less sampled | 68.51 [68.29, 68.74] | 68.71 [68.40, 69.02] | 68.32 [68.01, 68.63] | 0.39 [-0.04, 0.84] |
| Same pulse, decisions differ | 74.69 [74.41, 74.98] | 74.95 [74.54, 75.34] | 74.43 [74.04, 74.83] | 0.52 [-0.05, 1.08] |
| Same pulse, both correct | 65.32 [65.07, 65.58] | 65.54 [65.17, 65.90] | 65.11 [64.75, 65.47] | 0.43 [-0.08, 0.95] |
| Fixed command, both correct | 65.89 [65.65, 66.13] | 66.07 [65.72, 66.42] | 65.71 [65.37, 66.06] | 0.36 [-0.13, 0.86] |
| Replay aligned | 50.00 [50.00, 50.00] | 50.00 [50.00, 50.00] | 50.00 [50.00, 50.00] | 0.00 [0.00, 0.00] |
| Blind | 50.00 [50.00, 50.00] | 50.00 [50.00, 50.00] | 50.00 [50.00, 50.00] | 0.00 [0.00, 0.00] |
| Active minus replay | 27.98 [27.85, 28.11] | 28.06 [27.88, 28.25] | 27.89 [27.71, 28.07] | 0.17 [-0.08, 0.43] |
| Active minus blind | 27.98 [27.85, 28.11] | 28.07 [27.89, 28.25] | 27.89 [27.71, 28.07] | 0.17 [-0.08, 0.43] |
| Reversal old history | -0.05 [-0.10, -0.00] | 0.00 [-0.06, 0.07] | -0.10 [-0.17, -0.03] | 0.11 [0.01, 0.20] |
| Reversal old lookup | 0.00 [0.00, 0.00] | 0.00 [0.00, 0.00] | 0.00 [0.00, 0.00] | 0.00 [0.00, 0.00] |
| Sham old history | 4.29 [4.19, 4.38] | 4.31 [4.18, 4.45] | 4.26 [4.12, 4.39] | 0.06 [-0.13, 0.25] |
| Sham old lookup | 37.55 [37.46, 37.64] | 37.53 [37.40, 37.66] | 37.57 [37.44, 37.69] | -0.03 [-0.22, 0.14] |
| Sham new history | 0.02 [-0.02, 0.06] | 0.02 [-0.03, 0.08] | 0.03 [-0.03, 0.08] | -0.01 [-0.08, 0.07] |
| Sham new lookup | 0.00 [0.00, 0.00] | 0.00 [0.00, 0.00] | 0.00 [0.00, 0.00] | 0.00 [0.00, 0.00] |

## Decision rules

| Interval check | Outcome |
| --- | --- |
| Historical pairing above 5 | Met |
| Command 0 above 50 | Met |
| Command 1 above 50 | Met |
| Correct lookup above 5 | Met |
| Interaction above 5 | Met |
| Same pulse, both correct above 50 | Met |
| Fixed command, both correct above 50 | Met |
| Sham old history above 5 | Missed |
| Active minus replay above 5 | Met |
| Active minus blind above 5 | Met |
| A→B primary above zero | Met |
| B→A primary above zero | Met |
| Directional difference within ±5 | Equivalent |
| Reversal old history within ±5 of zero | Equivalent |
| Reversal old lookup within ±5 of zero | Equivalent |
| Sham new history within ±5 of zero | Equivalent |
| Sham new lookup within ±5 of zero | Equivalent |
| Replay aligned within ±5 of 50% | Equivalent |
| Blind within ±5 of 50% | Equivalent |
| Shuffled aligned within ±5 of 50% | Outside |

## Polarity strata

| Endpoint | A→B polarity 0 | A→B polarity 1 | B→A polarity 0 | B→A polarity 1 |
| --- | --- | --- | --- | --- |
| Historical pairing | 19.94 | 20.08 | 19.63 | 19.90 |
| Correct lookup | 56.15 | 56.11 | 55.70 | 55.86 |
| Shuffled lookup gap | 16.27 | 15.96 | 16.45 | 16.06 |
| Interaction | 39.87 | 40.16 | 39.26 | 39.80 |
| Active aligned | 78.07 | 78.06 | 77.85 | 77.93 |
| Active inverted | 21.93 | 21.94 | 22.15 | 22.07 |
| Shuffled aligned | 58.14 | 57.98 | 58.22 | 58.03 |
| Shuffled inverted | 41.86 | 42.02 | 41.78 | 41.97 |
| Command 0 | 78.26 | 78.19 | 77.55 | 77.81 |
| Command 1 | 77.89 | 77.93 | 78.15 | 78.05 |
| More sampled | 87.52 | 87.32 | 87.50 | 87.43 |
| Less sampled | 68.62 | 68.79 | 68.20 | 68.43 |

## Final matched decisions

The two columns of command accuracy use the aligned read. Every command has 16 food and 16 trap cases. Energy includes the probe cost.

| Branch | Site | History | Aligned | Inverted | Command 0 | Command 1 | Stay food | Leave trap | Energy |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Reversal | old | Active | 50.00 | 50.00 | 50.03 | 49.98 | 45.12 | 54.88 | -2.00 |
| Reversal | old | Shuffled | 50.05 | 50.05 | 50.05 | 50.04 | 46.55 | 53.55 | -1.99 |
| Reversal | old | Replay | 50.04 | 50.04 | 50.04 | 50.03 | 49.25 | 50.82 | -2.00 |
| Reversal | old | Blind | 50.04 | — | 50.04 | 50.04 | 49.23 | 50.84 | -2.00 |
| Reversal | old | Labelled copy | 50.00 | 50.00 | 50.03 | 49.98 | 45.12 | 54.88 | -2.00 |
| Reversal | new | Active | 77.98 | 22.02 | 77.95 | 78.00 | 66.11 | 89.85 | 1.36 |
| Reversal | new | Shuffled | 58.09 | 41.91 | 58.17 | 58.02 | 49.78 | 66.41 | -1.03 |
| Reversal | new | Replay | 50.00 | 50.00 | 50.14 | 49.87 | 50.00 | 50.00 | -2.00 |
| Reversal | new | Blind | 50.00 | — | 50.14 | 49.86 | 50.00 | 50.00 | -2.00 |
| Reversal | new | Labelled copy | 77.98 | 22.02 | 77.95 | 78.00 | 66.11 | 89.85 | 1.36 |
| Sham | old | Active | 68.77 | 31.23 | 68.70 | 68.84 | 43.81 | 93.74 | 0.25 |
| Sham | old | Shuffled | 64.49 | 35.51 | 64.44 | 64.53 | 46.41 | 82.56 | -0.26 |
| Sham | old | Replay | 50.00 | 50.00 | 49.87 | 50.13 | 50.00 | 50.00 | -2.00 |
| Sham | old | Blind | 50.00 | — | 49.87 | 50.13 | 50.00 | 50.00 | -2.00 |
| Sham | old | Labelled copy | 68.77 | 31.23 | 68.70 | 68.84 | 43.81 | 93.74 | 0.25 |
| Sham | new | Active | 50.02 | 50.02 | 50.03 | 50.02 | 42.35 | 57.70 | -2.00 |
| Sham | new | Shuffled | 50.00 | 50.00 | 50.00 | 49.99 | 42.69 | 57.31 | -2.00 |
| Sham | new | Replay | 50.01 | 50.01 | 50.03 | 49.99 | 43.30 | 56.72 | -2.00 |
| Sham | new | Blind | 50.01 | — | 50.01 | 50.01 | 43.03 | 56.98 | -2.00 |
| Sham | new | Labelled copy | 50.02 | 50.02 | 50.03 | 50.02 | 42.35 | 57.70 | -2.00 |

## Command coverage and shuffling

Visit counts are mean cumulative online observations at this physical marker. Missing counts include all roots, including those without visits. Changed labels are weighted by observations. Unchanged roots include empty permutations.

| Branch | Site | Command 0 | Command 1 | One missing | Both missing | Any missing command–pulse cell | Unchanged | Changed % |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Acquisition | old | 216.27 | 217.15 | 18092 | 1574 | 29430 | 19864 | 0.44 |
| Acquisition | new | 39.86 | 38.71 | 11087 | 9393 | 27144 | 21381 | 5.69 |
| Reversal | old | 549.84 | 552.03 | 2 | 0 | 6 | 2 | 4.75 |
| Reversal | new | 1759.98 | 1746.15 | 2256 | 0 | 6765 | 2628 | 0.46 |
| Sham | old | 2217.64 | 2231.31 | 18057 | 0 | 28680 | 18490 | 0.05 |
| Sham | new | 80.32 | 78.73 | 0 | 0 | 0 | 0 | 24.13 |

## Free-choice bridge

Switch rates require old preference before, a donor visit to new and new preference after. All denominators include every root.

| Branch | History | Exposed % | Switch % | New choice % | Balanced % | Energy |
| --- | --- | --- | --- | --- | --- | --- |
| Reversal | Active | 100.00 | 89.53 | 99.99 | 87.45 | 2.49 |
| Reversal | Shuffled | 100.00 | 87.95 | 98.79 | 81.81 | 1.82 |
| Reversal | Replay | 100.00 | 89.93 | 99.92 | 49.82 | -2.02 |
| Reversal | Blind | 100.00 | 89.54 | 99.99 | 49.95 | -2.01 |
| Reversal | Labelled copy | 100.00 | 89.53 | 99.99 | 87.45 | 2.49 |
| Sham | Active | 100.00 | 0.00 | 0.00 | 87.50 | 2.50 |
| Sham | Shuffled | 100.00 | 0.69 | 0.78 | 84.92 | 2.19 |
| Sham | Replay | 100.00 | 0.61 | 0.61 | 49.98 | -2.00 |
| Sham | Blind | 100.00 | 0.00 | 0.00 | 49.96 | -2.00 |
| Sham | Labelled copy | 100.00 | 0.00 | 0.00 | 87.50 | 2.50 |

## Matched accuracy over time at the new marker in reversal

| Bouts | Active | Active inverted | Shuffled | Shuffled inverted | Replay | Blind | Copy |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0 | 50.00 | 50.00 | 50.01 | 50.01 | 50.00 | 50.00 | 50.00 |
| 64 | 56.24 | 43.76 | 55.84 | 44.16 | 49.98 | 50.00 | 56.24 |
| 128 | 60.59 | 39.41 | 55.51 | 44.49 | 50.02 | 50.00 | 60.59 |
| 256 | 66.61 | 33.39 | 55.74 | 44.26 | 49.96 | 50.00 | 66.61 |
| 512 | 72.98 | 27.02 | 56.56 | 43.44 | 50.03 | 50.00 | 72.98 |
| 1024 | 76.77 | 23.23 | 57.68 | 42.32 | 49.95 | 50.00 | 76.77 |
| 2048 | 77.88 | 22.12 | 58.07 | 41.93 | 50.00 | 50.00 | 77.88 |
| 4096 | 77.98 | 22.02 | 58.09 | 41.91 | 50.00 | 50.00 | 77.98 |

The shared acquisition snapshot uses the original channel. All subsequent rows use the reversal channel. Each root was resampled as a unit within marker and polarity, using 10,000 draws, PCG64 seed 122013 and linear percentile interpolation.
