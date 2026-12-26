# Stage 9 · Results

[Approved design](DESIGN.md) · [Acquisition audit CSV](acquisition.csv.gz) · [Held-out assessment CSV](assessments.csv.gz) · [Seed summary](seed-summary.csv)

The analysis uses 2,048 independent active–replay pairs. There are 512 pairs in each direction-by-condition cell. The old marker is the same physical marker at every checkpoint. The score tracks the complementary new marker in both true reversal and sham. Brackets give pointwise 95% intervals from 10,000 paired seed-bootstrap resamples stratified across the four assignment cells (PCG64, seed 72049, linear percentiles).

## Primary contrast

| Reversal direction | Active reversal effect (pp) | Replay reversal effect (pp) | Active minus replay (pp) |
| --- | ---: | ---: | ---: |
| Pooled | +100.00 [+100.00, +100.00] | -3.57 [-8.99, +1.87] | +103.57 [+98.13, +108.99] |
| A→B | +100.00 [+100.00, +100.00] | -3.97 [-11.87, +3.87] | +103.97 [+96.13, +111.87] |
| B→A | +100.00 [+100.00, +100.00] | -3.18 [-10.50, +4.64] | +103.18 [+95.36, +110.50] |

The A→B minus B→A contrast was **+0.79 [-10.05, +11.69] points**.
The true-reversal active learners chose the old marker before the change at **100.00 [100.00, 100.00]%** and the new marker at the final checkpoint at **100.00 [100.00, 100.00]%**. Active sham learners chose the old marker at the final checkpoint at **100.00 [100.00, 100.00]%**.

| Approved check | Result |
| --- | --- |
| Primary contrast interval wholly above +5 points | Met |
| Active true reversal favored the old marker before the change | Met |
| Active true reversal favored the new marker at the final checkpoint | Met |
| Active sham still favored the old marker at the final checkpoint | Met |
| Active reversal effect interval wholly above zero | Met |
| Replay reversal effect interval within ±5 points | Unmet |
| A→B primary contrast interval wholly above zero | Met |
| B→A primary contrast interval wholly above zero | Met |
| A→B minus B→A primary contrast interval within ±5 points | Unmet |

## First-probe trajectory

| Additional exposures | Active true reversal (%) | Active sham (%) | Replay true reversal (%) | Replay sham (%) |
| ---: | ---: | ---: | ---: | ---: |
| 0 | 0.00 [0.00, 0.00] | 0.00 [0.00, 0.00] | 50.37 [47.40, 53.36] | 48.63 [45.59, 51.64] |
| 64 | 0.00 [0.00, 0.00] | 0.00 [0.00, 0.00] | 47.67 [44.66, 50.63] | 47.51 [44.47, 50.52] |
| 128 | 0.00 [0.00, 0.00] | 0.00 [0.00, 0.00] | 47.12 [44.17, 50.15] | 50.45 [47.42, 53.48] |
| 256 | 46.78 [43.74, 49.85] | 0.00 [0.00, 0.00] | 49.40 [46.39, 52.44] | 50.58 [47.44, 53.60] |
| 512 | 100.00 [100.00, 100.00] | 0.00 [0.00, 0.00] | 47.25 [44.25, 50.27] | 49.09 [46.09, 52.07] |

Rows show first probes at the new marker, with intervals for descriptive context.

## Replay calibration by direction

| Direction and condition | Replay first probe at new marker, before (%) | Replay first probe at new marker, final (%) |
| --- | ---: | ---: |
| A-to-B, true-reversal | 50.29 [46.09, 54.62] | 43.92 [39.66, 48.28] |
| A-to-B, sham | 50.87 [46.57, 55.19] | 48.47 [44.10, 52.77] |
| B-to-A, true-reversal | 50.45 [46.25, 54.64] | 50.58 [46.31, 54.90] |
| B-to-A, sham | 46.39 [42.11, 50.66] | 49.70 [45.32, 53.97] |

The Stage 8 45–55% band serves as a descriptive check on these absolute rates. The approved Stage 9 replay gate applies to the true-minus-sham change.

## Position diagnostics

| Final checkpoint context | Active true reversal (%) | Active sham (%) | Replay true reversal (%) | Replay sham (%) |
| --- | ---: | ---: | ---: | ---: |
| Cells 3–11 | 100.00 [100.00, 100.00] | 0.00 [0.00, 0.00] | 47.20 [44.20, 50.23] | 49.13 [46.13, 52.14] |
| Cells 9–17 | 100.00 [100.00, 100.00] | 0.00 [0.00, 0.00] | 47.29 [44.29, 50.29] | 49.06 [46.08, 52.05] |
| Cells 23–31 | 100.00 [100.00, 100.00] | 0.00 [0.00, 0.00] | 47.31 [44.31, 50.33] | 49.13 [46.14, 52.12] |
| Cells 30–38 | 100.00 [100.00, 100.00] | 0.00 [0.00, 0.00] | 47.19 [44.18, 50.23] | 49.02 [46.03, 52.03] |
| Old marker on left | 100.00 [100.00, 100.00] | 0.00 [0.00, 0.00] | 47.25 [44.25, 50.27] | 49.05 [46.05, 52.04] |
| Old marker on right | 100.00 [100.00, 100.00] | 0.00 [0.00, 0.00] | 47.25 [44.24, 50.29] | 49.12 [46.13, 52.11] |

## Secondary stay-or-leave decisions

| Direction and condition | Active balanced accuracy, before (%) | Active, final (%) | Replay, before (%) | Replay, final (%) |
| --- | ---: | ---: | ---: | ---: |
| A-to-B, true-reversal | 87.70 [87.23, 88.18] | 87.54 [86.99, 88.06] | 50.54 [48.14, 52.83] | 50.05 [47.82, 52.23] |
| A-to-B, sham | 87.35 [86.85, 87.83] | 87.23 [86.72, 87.73] | 49.22 [46.87, 51.59] | 49.37 [47.02, 51.75] |
| B-to-A, true-reversal | 87.57 [87.07, 88.07] | 87.60 [87.11, 88.07] | 49.76 [47.37, 52.11] | 51.17 [48.87, 53.50] |
| B-to-A, sham | 87.39 [86.89, 87.88] | 87.52 [86.99, 88.02] | 49.64 [47.26, 52.08] | 50.02 [47.62, 52.41] |

At the final checkpoint in true reversal, active-minus-replay balanced accuracy was **+36.96 [+35.35, +38.55] percentage points**.

| Final outcome | Active true reversal | Active sham | Replay true reversal | Replay sham |
| --- | ---: | ---: | ---: | ---: |
| Stay given food (%) | 87.60 [87.07, 88.10] | 87.24 [86.70, 87.76] | 50.64 [48.99, 52.30] | 49.34 [47.62, 51.05] |
| Leave given trap (%) | 87.54 [87.02, 88.04] | 87.51 [87.01, 88.02] | 50.58 [48.96, 52.24] | 50.05 [48.33, 51.80] |
| Net energy per bout | 2.51 [2.46, 2.55] | 2.48 [2.44, 2.53] | -1.93 [-2.12, -1.74] | -2.04 [-2.24, -1.84] |

## Interpretation

Across both directions the active learners kept the old marker through the first 128 update exposures. At 256 exposures they chose the new marker in 46.78% of true-reversal bouts. At 512 the same learners chose it in every true-reversal bout, while active sham learners still chose the old marker throughout. The held-out scenes were shared across checkpoints and the assays did not update training. This is evidence of redirecting a probe after a real contingency reversal with cumulative memory retained.

The +103.57-point primary estimate is a difference of changes, so it can exceed 100 points. In this run it combines a +100.00-point active reversal effect with a −3.57-point replay estimate. The replay interval includes zero and extends beyond the approved ±5-point band. Direction-specific advantages were both positive, and their difference was too imprecise for the approved ±5-point equivalence claim. The pooled effect is clear on this sample, while both stronger checks remain unresolved. The secondary stay-or-leave results support use of the new site's pulse after adaptation under guided exposure.

## Verification and raw data

The acquisition audit contains 1,572,864 shared exposure rows. The assessment file contains 655,360 pre-outcome arm rows across five checkpoints. Verified all 512-pair cells, the balanced acquisition factorial, fixed old and new marker labels, the retained control assignment in sham, the time of the real reversal, common scenes across arms and checkpoints, and the pre-feedback scoring window. Both compressed CSVs reproduce byte for byte when decompressed. M4 remains a historical reference in [Stage 7](../07-active-probing/README.md).

| File | Row and field definitions |
| --- | --- |
| `acquisition.csv.gz` | One row per training seed and exposure. Exposures 1–256 are initial acquisition and 257–768 are updates. The row records the presented marker, the marker that currently supports control, the donor, replay, and shadow probe commands, the response polarity and noise flip, and the cost, pulse, and payout shared by the two learners. |
| `assessments.csv.gz` | One row per training seed, update checkpoint, bout, and arm. `marker_0_food` refers to A and `marker_1_food` to B. `chosen_marker` and `chosen_position` identify the first probe. `stay` is scored at `decision_tick`, before `feedback_tick`. `net_energy` includes the probe cost. |
| `seed-summary.csv` | One row per training seed, update checkpoint, and arm. It aggregates the 32 held-out bouts into first-probe share at the new marker, balanced and bait-specific decision accuracy, and mean net energy. Each seed keeps its original direction and condition for the bootstrap. |
