# Stage 8 · Results

[Approved design](DESIGN.md) · [Acquisition audit](acquisition.csv) · [Transfer trials](trials.csv) · [Seed summary](seed-summary.csv)

The run used 512 acquisition–transfer pairs, 256 per informative marker, with 64 transfer bouts per arm per seed. The score is choosing the site made informative by that agent’s acquisition history. Percentages and paired differences weight seeds equally. Brackets give pointwise 95% stratified paired bootstrap intervals.

## First probe

| Informative marker | Active (%) | Yoked replay (%) | Active − replay (points) |
| --- | ---: | ---: | ---: |
| Both groups | 100.00 [100.00, 100.00] | 45.98 [41.81, 50.24] | +54.02 [+49.76, +58.19] |
| A | 100.00 [100.00, 100.00] | 46.03 [40.00, 52.05] | +53.97 [+47.95, +60.00] |
| B | 100.00 [100.00, 100.00] | 45.94 [40.08, 51.83] | +54.06 [+48.17, +59.92] |

The A-minus-B difference in paired advantage was **-0.10 [-8.49, +8.26] points**.

| Approval criterion | Result |
| --- | --- |
| Paired active-minus-replay interval wholly above +5 points | Met |
| Active first-probe interval wholly above 50% | Met |
| Replay first-probe interval inside 45–55% | Unmet |
| A-minus-B difference in paired advantage inside ±5 points | Unmet |

| Acquisition assignment | Active first chose marker A (%) | Replay first chose marker A (%) |
| --- | ---: | ---: |
| A informative | 100.00 [100.00, 100.00] | 46.03 [40.00, 52.05] |
| B informative | 0.00 [0.00, 0.00] | 54.06 [48.17, 59.92] |

## Position diagnostics

| Position context | Active (%) | Yoked replay (%) | Active − replay (points) |
| --- | ---: | ---: | ---: |
| Cells 6–14 | 100.00 [100.00, 100.00] | 45.84 [41.66, 50.07] | +54.16 [+49.93, +58.34] |
| Cells 12–20 | 100.00 [100.00, 100.00] | 46.18 [41.98, 50.44] | +53.82 [+49.56, +58.02] |
| Cells 22–30 | 100.00 [100.00, 100.00] | 45.96 [41.77, 50.23] | +54.04 [+49.77, +58.23] |
| Cells 28–36 | 100.00 [100.00, 100.00] | 45.96 [41.75, 50.21] | +54.04 [+49.79, +58.25] |
| Informative on the left | 100.00 [100.00, 100.00] | 45.98 [41.80, 50.23] | +54.02 [+49.77, +58.20] |
| Informative on the right | 100.00 [100.00, 100.00] | 45.99 [41.81, 50.25] | +54.01 [+49.75, +58.19] |

The paired advantage with the informative site on the left minus that with it on the right was **+0.01 [-0.20, +0.23] points**. Layout rows are descriptive diagnostics.

## Secondary stay-or-leave decision

| Informative marker | Active balanced accuracy (%) | Replay balanced accuracy (%) | Active − replay (points) |
| --- | ---: | ---: | ---: |
| Both groups | 87.32 [86.97, 87.67] | 50.01 [47.76, 52.16] | +37.31 [+35.13, +39.59] |
| A | 87.12 [86.61, 87.63] | 49.81 [46.62, 52.86] | +37.31 [+34.16, +40.52] |
| B | 87.52 [87.05, 88.01] | 50.22 [47.09, 53.25] | +37.31 [+34.23, +40.47] |

| Pooled secondary outcome | Active | Replay | Active − replay |
| --- | ---: | ---: | ---: |
| Stay given food (%) | 87.36 [86.84, 87.85] | 50.08 [47.81, 52.24] | +37.28 [+35.04, +39.63] |
| Leave given trap (%) | 87.29 [86.78, 87.78] | 49.94 [47.62, 52.20] | +37.34 [+35.04, +39.71] |
| Net energy per bout | 2.48 [2.44, 2.52] | -1.99 [-2.26, -1.74] | +4.47 [+4.21, +4.74] |

## Interpretation

Active first-probe choice tracked the informative marker in every recorded transfer bout, in both acquisition groups and at every tested location. The primary paired advantage exceeded the approved threshold. Replay's interval crossed the lower edge of the chance band, and the marker-group difference was too imprecise to establish practical equivalence within ±5 points. The prespecified strong interpretation therefore remains unresolved. A point estimate near zero for the A–B difference is insufficient to establish equivalence.

The secondary effect was present in both marker assignments. Active learning used the pulse to make the pre-outcome stay-or-leave decision more accurately, while replay accuracy was near chance. The position breakdown shows that the observed first-choice advantage was present on both sides and across all four held-out layouts. Position invariance is built into the tabular representation, and the marker convention carries across transfer. These results address probe choice and response use under this task. Changes in viability, autonomous organization, and adaptation after a reversal within the same learner remain separate questions.

## Verification

The acquisition audit has 131,072 shared exposure records. The informative response flipped on 8,106 of 65,536 exposures (12.37%), and the other response on 8,286 of 65,536 (12.64%). The transfer file has 65,536 arm rows. Verified the exact acquisition factorial in every block, equal marker allocation, identical observable world states within pairs, transfer position balance, and decision timing. Both Stage 8 CSVs and the archived Stage 6 and 7 CSVs reproduced byte for byte. M4 appears only as the historical reference in [Stage 7](../07-active-probing/README.md).
