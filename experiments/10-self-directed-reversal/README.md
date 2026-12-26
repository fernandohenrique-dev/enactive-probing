# Stage 10 · Self-directed reversal results

[Approved protocol](DESIGN.md) · [Frozen assay summaries](assays.csv.gz) · [Online probe counts](diagnostics.csv.gz) · [Online audit traces](trace.csv.gz) · [Analysis script](analyze.py)

The analysis keeps all 32,768 approved seed blocks and pairs true reversal with sham from each block's single learned history. The unit of inference is the seed block. Brackets give pointwise 95% intervals from 10,000 whole-block bootstrap draws stratified by marker and polarity.

## Final effects

Values are percentage points. A reversal effect is final new-marker share in true reversal minus sham. Both branches have the same pre-switch assay within each block.

| Contrast | Pooled | A→B | B→A |
| --- | ---: | ---: | ---: |
| Active reversal effect | +6.02 [+5.76, +6.27] | +5.95 [+5.59, +6.32] | +6.08 [+5.73, +6.45] |
| Exact replay reversal effect | +32.37 [+31.88, +32.88] | +32.61 [+31.91, +33.33] | +32.13 [+31.41, +32.85] |
| Action-blind reversal effect | +6.03 [+5.78, +6.28] | +5.95 [+5.60, +6.32] | +6.10 [+5.75, +6.47] |
| Active minus exact replay | -26.35 [-26.83, -25.88] | -26.66 [-27.34, -25.99] | -26.05 [-26.73, -25.39] |
| Within-learner switch excess | +0.78 [+0.69, +0.88] | +0.83 [+0.70, +0.97] | +0.74 [+0.62, +0.87] |

The A→B minus B→A primary contrast was **-0.61 [-1.56, +0.34] pp**.

## Approved checks

| Criterion | Result |
| --- | --- |
| Active pre-switch old-site preference above 50% | Met |
| Active final true-reversal new-site preference above 50% | Unmet |
| Active final sham old-site preference above 50% | Met |
| Active reversal effect above zero | Met |
| Within-learner switch excess above zero | Met |
| Pooled active-minus-replay advantage above +5 pp | Unmet |
| Replay effect within ±5 pp pooled and in both directions | Unmet |
| Action-blind effect within ±5 pp pooled and in both directions | Unmet |
| Active-minus-replay contrast above zero in both directions | Unmet |
| Difference between directions within ±5 pp | Met |

| Active preference used in the decision rule | Percent with 95% interval |
| --- | ---: |
| Pre-switch old marker | 89.66 [89.33, 89.99] |
| Final new marker in true reversal | 11.07 [10.74, 11.41] |
| Final old marker in sham | 94.94 [94.71, 95.19] |

## First-probe trajectory

Values are percentages of frozen bouts with a first probe at the new marker. The two columns for each arm show true reversal and sham, respectively.

| Bouts after boundary | Active reversal | Active sham | Replay reversal | Replay sham | Action-blind reversal | Action-blind sham |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 10.34 | 10.34 | 9.91 | 9.91 | 10.31 | 10.31 |
| 64 | 10.12 | 9.91 | 9.87 | 9.48 | 10.12 | 9.89 |
| 128 | 10.22 | 9.60 | 10.34 | 9.20 | 10.21 | 9.58 |
| 256 | 10.33 | 9.03 | 11.63 | 8.64 | 10.34 | 9.01 |
| 512 | 10.42 | 8.29 | 16.43 | 7.95 | 10.43 | 8.27 |
| 1,024 | 10.54 | 7.32 | 23.85 | 7.03 | 10.55 | 7.30 |
| 2,048 | 10.76 | 6.18 | 31.95 | 6.00 | 10.76 | 6.17 |
| 4,096 | 11.07 | 5.06 | 37.31 | 4.94 | 11.07 | 5.05 |

## Visits and within-learner switches

A counted switch requires pre-switch preference for old, a post-boundary visit at the new site, and final preference for new. A passive reproduction is a switch pattern in either matched passive learner on a block that switched in the active arm. This overlap is descriptive. The passive equivalence checks use reversal effects over all blocks.

| Branch | Never visited new | Visited without switching | Switched, passive pattern absent | Switched, passive pattern present | Median first visit among visitors |
| --- | ---: | ---: | ---: | ---: | ---: |
| True reversal | 29,104 | 3,407 | 3 | 254 | 1 |
| Sham | 29,376 | 3,392 | 0 | 0 | 1 |

No-visit trajectories are censored at 4,096 bouts. They stay in the switch and preference denominators.

Of 257 active switches in true reversal, 248 had a matching switch in exact replay and 251 had one in the action-blind arm. The two overlaps can include the same block.

| Final active preference diagnostic | True reversal (%) | Sham (%) |
| --- | ---: | ---: |
| Final snapshot | 11.07 | 5.06 |
| New-site counts held at pre-switch values | 10.71 | 5.08 |

The frozen diagnostic retains the realized old-site history. It does not model how the learner would have sampled online with its new-site updates removed.

## Position and secondary decision measures

| Final first probe at new marker | Active reversal (%) | Active sham (%) |
| --- | ---: | ---: |
| Old marker on left | 11.07 | 5.06 |
| Old marker on right | 11.07 | 5.06 |
| Cells 4–12 | 11.07 | 5.06 |
| Cells 11–19 | 11.07 | 5.06 |
| Cells 20–28 | 11.07 | 5.06 |
| Cells 29–37 | 11.07 | 5.06 |

| Final branch and arm | Balanced accuracy (%) | Stay with food (%) | Leave trap (%) | Net energy per bout |
| --- | ---: | ---: | ---: | ---: |
| true-reversal · active | 54.07 | 54.27 | 53.88 | -1.51 |
| true-reversal · replay | 50.06 | 52.30 | 47.83 | -1.99 |
| true-reversal · action-blind | 49.93 | 50.10 | 49.76 | -2.01 |
| sham · active | 85.57 | 86.80 | 84.35 | 2.27 |
| sham · replay | 50.26 | 51.74 | 48.78 | -1.97 |
| sham · action-blind | 50.00 | 51.10 | 48.89 | -2.00 |

Stay-or-leave accuracy remains secondary. M4 remains a [historical reference](../07-active-probing/README.md).

## Interpretation

The full approved criteria were unmet. Active learners chose the new site in 10.34% of frozen bouts before the boundary, 11.07% at the end of true reversal, and 5.06% at the end of sham. The active contrast combines a +0.73-point change in true reversal with a -5.28-point change in sham.

88.82% of active learners never sampled the new site after true reversal. This limits the information they could gather about the new contingency. The exact replay assay measures preference after yoked exposure. The donor still decides which places its passive partner samples.

## Archive verification

The analysis checked all 32,768 assignments, all 1,540,096 frozen assay summaries, all 491,520 online checkpoint records, and 557,056 shared online audit events.

- `assays.csv.gz` holds one row per root, checkpoint, branch, and arm. The pre-switch result is stored once and shared. Counts refer to 32 scenes. Net energy is a sum across those scenes. The `frozen-new` rows are final diagnostic snapshots.
- `diagnostics.csv.gz` holds one row per root, branch, and checkpoint. Fields such as `m0_c1_p0_food` count the specified marker, donor command, pulse, and terminal bait type within the preceding interval. `first_new_probe` is cumulative in each phase and blank before the first visit.
- `trace.csv.gz` holds one record per realized donor probe for the 32 lowest roots in each direction. Site, pulse, and terminal outcome were shared with both passive learners. The replay command is a separate field. Both physical sites' latent draws are audit fields only.
