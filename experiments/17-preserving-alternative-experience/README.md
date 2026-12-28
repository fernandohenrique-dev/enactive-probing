# Stage 17 · Does keeping a recent sample help the agent recognize change?

[Interpretation and reproduction](NOTES.md) · [Approved protocol](DESIGN.md) · [Verification](AUDIT.md) · [All paired intervals](intervals.csv) · [Panel contributions](panels.csv) · [Survival curves](survival.csv)

**The primary target was missed.** The difference in recognition at 48 bouts was positive but its entire 95% interval was below +1 point. The central claim is unconfirmed. All subsequent checks are exploratory.

H reads recent physical visits. A reads lifetime exposure. Each trained policy has 144 states and 288 action values. There were 128 panels, 32,768 held-out roots and four settings per root. Each arm includes all 131,072 paired starting conditions and 262,144 lives, including every collapse.

## The six ordered decisions

Differences are in percentage points. The brackets show paired 95% percentile intervals from 10,000 whole-panel resamples. Decisions use the unrounded endpoints. Each row requires all its checks and the applicable support checks below. A pass on a later check cannot reverse an earlier miss.

| Order | Check (H − A unless stated) | Estimate [95% interval] | Rule | Outcome |
| --- | --- | --- | --- | --- |
| 1 | Net recognition at +48 | +0.619 [+0.351, +0.896] | > 1 | Miss |
| 1 | Positive component | +0.617 [+0.344, +0.897] | > 0 | Pass |
| 1 | Sham false switches | +0.060 [-0.017, +0.134] | < 1 | Pass |
| 2 | Lifetime overall | +1.368 [+0.091, +2.647] | > -2 | Pass |
| 2 | Lifetime in reversal | +1.768 [+0.846, +2.720] | > -2 | Pass |
| 2 | Lifetime in sham | +0.968 [-1.251, +3.186] | > -2 | Pass |
| 2 | Alive at end | +1.377 [+0.115, +2.642] | > -2 | Pass |
| 2 | Alive with token at +48, reversal | -2.020 [-6.979, +2.976] | > -2 | Inconclusive |
| 2 | Alive with token at +48, sham | -0.420 [-4.723, +3.939] | > -2 | Inconclusive |
| 3 | Readiness before change | +6.982 [+3.949, +10.053] | > 5 | Inconclusive |
| 3 | Readiness H − H1 | +2.718 [+0.077, +5.398] | > 0 | Pass |
| 3 | Readiness, boundary 193–256 | +3.998 [+1.805, +6.380] | > 0 | Pass |
| 3 | Supported absent − present | -0.201 [-4.309, +3.634] | > 5 | Miss |
| 3 | Untrained absent − present | +0.000 [+0.000, +0.000] | = 0 | Pass |
| 4 | Earlier behavior under A, HA − AA | +3.541 [+2.860, +4.247] | > 0 | Pass |
| 4 | Intact H − recent omission | -0.029 [-0.064, +0.008] | > 0 | Inconclusive |
| 4 optional | Older − recent omission | -0.002 [-0.032, +0.027] | > 0 | Inconclusive |
| 5 | Recognition H − D | -0.011 [-0.203, +0.174] | > 0 | Inconclusive |
| 5 | Recognition H − K | +0.351 [+0.072, +0.635] | > 0 | Pass |
| 5 | Recognition H − Y | +1.200 [+0.961, +1.450] | > 0 | Pass |
| 5 | Lifetime H − G | -0.203 [-1.205, +0.738] | > -2 | Pass |
| 5 | Lifetime H − R | -2.362 [-3.362, -1.427] | > -2 | Inconclusive |
| 6 | Recognition A→B | +0.613 [+0.340, +0.893] | > 0 | Pass |
| 6 | Recognition B→A | +0.624 [+0.327, +0.928] | > 0 | Pass |
| 6 | Direction difference | -0.011 [-0.206, +0.186] | inside ±5 | Pass |
| 6 | Retained switching at horizon | +1.623 [+0.742, +2.551] | > -2 | Pass |

Support requires at least 1% of all 131,072 assigned prefixes and at least 64 panels. Both bit levels require training observations for both actions in both rows.

| Support | Prefixes | Share | Panels | Outcome |
| --- | --- | --- | --- | --- |
| Absent | 46,930 | 35.805% | 128 | Pass |
| Present | 28,749 | 21.934% | 127 | Pass |
| Recent removal | 29,913 | 22.822% | 127 | Pass |
| Distinct older pair | 22,031 | 16.808% | 127 | Pass |

## How to read the score

Before the boundary the learner must prefer the old site. Both branches must still be alive at assessment. A visit followed by a strict preference for the new site in reversal, together with a strict old preference in sham, earns +100. The opposite combination earns −100. All other pairs earn zero. These are net points per hundred assignments, distinct from classification accuracy.

H1 clamps H's input to present. D tracks recent redirects. K redirects whenever the comparison would lapse and a token remains. Y uses another root's sham schedule. G always follows. R schedules one random slot per 64 bouts.

| Policy | Ready % | Positive pairs | Negative pairs | Net +48 | Bouts alive | Lifetime % | Survived % | Collapses |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| H | 23.415 | 3,166 | 137 | 2.311 | 1,967.79 | 48.042 | 45.623 | 142,545 |
| A | 16.433 | 2,357 | 139 | 1.692 | 1,911.75 | 46.674 | 44.246 | 146,156 |
| D | 23.413 | 3,216 | 172 | 2.322 | 1,961.65 | 47.892 | 45.470 | 142,946 |
| H1 | 20.698 | 2,422 | 196 | 1.698 | 1,849.86 | 45.163 | 42.796 | 149,958 |
| K | 92.145 | 2,772 | 203 | 1.960 | 2,222.63 | 54.263 | 51.642 | 126,767 |
| Y | 17.894 | 1,496 | 40 | 1.111 | 1,651.74 | 40.326 | 37.925 | 162,725 |
| G | 0.000 | 2 | 0 | 0.002 | 1,976.09 | 48.244 | 45.472 | 142,942 |
| R | 16.933 | 788 | 58 | 0.557 | 2,064.55 | 50.404 | 47.689 | 137,129 |

## Time and starting conditions

| Checkpoint or stratum | Recognition H − A |
| --- | --- |
| 12 bouts | +0.024 [-0.050, +0.101] |
| 48 bouts | +0.619 [+0.351, +0.896] |
| 256 bouts | +1.547 [+0.644, +2.496] |
| Horizon | +1.588 [+0.648, +2.572] |
| Common living support only at +48 | +0.813 [+0.405, +1.238] |
| Reserve 64 | +0.412 [+0.235, +0.598] |
| Reserve 192 | +0.826 [+0.354, +1.314] |
| Surcharge 0 | +0.404 [-0.020, +0.844] |
| Surcharge 4 | +0.833 [+0.504, +1.167] |

The horizon score uses preference immediately before the boundary. The separate retained-switching check uses the preference after acquisition and subtracts sham from reversal, as in Stage 16.

| Boundary | Readiness H % | Readiness A % | H − A |
| --- | --- | --- | --- |
| 1–64 | 36.031 | 28.974 | +7.057 [+3.743, +10.360] |
| 65–128 | 33.499 | 23.660 | +9.839 [+5.512, +14.115] |
| 129–192 | 17.211 | 10.135 | +7.076 [+3.682, +10.428] |
| 193–256 | 6.962 | 2.964 | +3.998 [+1.805, +6.380] |

## Sensor and history interventions

| Epoch | Absent only % | Present only % | Net redirect contrast | Supported net |
| --- | --- | --- | --- | --- |
| 0 | 0.000 | 0.000 | +0.000 [+0.000, +0.000] | +0.000 [+0.000, +0.000] |
| 64 | 10.146 | 15.017 | -4.871 [-8.767, -1.211] | -2.727 [-6.690, +0.990] |
| 256 | 12.691 | 14.545 | -1.854 [-5.904, +1.926] | -0.201 [-4.309, +3.634] |

The first two percentages count redirects selected for only one of the two input values on the same frozen H snapshots. Unavailable and unsupported assignments contribute zero in the supported estimate.

| Earlier policy | Later policy | Recognition at +48 |
| --- | --- | --- |
| H | H | +2.311 [+2.087, +2.546] |
| H | A | +5.233 [+4.570, +5.932] |
| A | H | +5.298 [+4.600, +6.037] |
| A | A | +1.692 [+1.550, +1.837] |


| Intervention | Difference |
| --- | --- |
| HA-AA | +3.541 [+2.860, +4.247] |
| HH-AH | -2.987 [-3.716, -2.281] |
| HH-HA | -2.922 [-3.647, -2.246] |
| AH-AA | +3.606 [+2.900, +4.365] |
| intact-minus | -0.029 [-0.064, +0.008] |
| conditional intact-minus | -0.127 [-0.278, +0.039] |
| older-minus | -0.002 [-0.032, +0.027] |
| conditional older-minus | -0.010 [-0.142, +0.124] |
| distinct only older-minus | -0.014 [-0.189, +0.165] |

The first letter identifies the history through the last pre-boundary bout. The second identifies the continuation. “Minus” denotes the recent record omission. Conditional estimates use only eligible prefixes. Identical and absent older controls stay in the overall denominator.

## Opportunity and survival

| Arm | Branch | Lifetime % | End alive % | Redirects before | From boundary | Per 1,000 pooled | Per 1,000 equal life | New visit % | Mean delay¹ | Debit deaths | Settlement deaths |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| H | reversal | 11.553 | 7.016 | 25.833 | 10.508 | 76.798 | 219.852 | 61.681 | 39.798 | 45,497 | 76,379 |
| H | sham | 84.530 | 84.231 | 25.833 | 9.763 | 10.281 | 74.277 | 31.654 | 21.925 | 9,871 | 10,798 |
| A | reversal | 9.785 | 5.199 | 24.679 | 8.109 | 81.808 | 226.294 | 48.750 | 46.338 | 46,633 | 77,625 |
| A | sham | 83.562 | 83.293 | 24.679 | 7.675 | 9.453 | 91.284 | 26.608 | 31.161 | 11,191 | 10,707 |
| D | reversal | 11.156 | 6.610 | 26.568 | 10.498 | 81.117 | 222.680 | 59.874 | 38.337 | 45,170 | 77,238 |
| D | sham | 84.628 | 84.331 | 26.568 | 9.827 | 10.499 | 72.203 | 31.776 | 22.208 | 9,820 | 10,718 |
| H1 | reversal | 9.310 | 4.918 | 30.812 | 7.467 | 100.378 | 258.435 | 44.939 | 33.854 | 44,943 | 79,683 |
| H1 | sham | 81.015 | 80.673 | 30.812 | 9.670 | 12.199 | 98.134 | 33.350 | 22.499 | 11,999 | 13,333 |
| K | reversal | 11.702 | 6.483 | 10.804 | 11.463 | 46.456 | 81.930 | 97.040 | 6.419 | 43,739 | 78,835 |
| K | sham | 96.825 | 96.801 | 10.804 | 51.247 | 15.646 | 18.763 | 97.200 | 6.438 | 1,515 | 2,678 |
| Y | reversal | 7.293 | 2.879 | 21.732 | 4.720 | 88.557 | 236.384 | 27.364 | 9.404 | 49,776 | 77,523 |
| Y | sham | 73.359 | 72.972 | 21.732 | 7.337 | 9.674 | 147.976 | 25.816 | 20.421 | 18,858 | 16,568 |
| G | reversal | 6.673 | 1.289 | 0.000 | 0.000 | 0.000 | 0.000 | 2.505 | 1.055 | 41,956 | 87,426 |
| G | sham | 89.816 | 89.655 | 0.000 | 0.000 | 0.000 | 0.000 | 2.499 | 1.006 | 3,548 | 10,012 |
| R | reversal | 8.099 | 2.760 | 1.892 | 3.291 | 15.624 | 15.557 | 87.877 | 34.513 | 42,623 | 84,831 |
| R | sham | 92.709 | 92.619 | 1.892 | 57.439 | 15.624 | 15.528 | 94.099 | 37.295 | 2,701 | 6,974 |

¹ Mean bouts to first observed feedback at the new site among lives receiving it, counting the boundary bout as one. The preceding column uses all lives.

| Schedule H − Y | Planned slots | Realized slots | Before boundary | Actual fee units |
| --- | --- | --- | --- | --- |
| reversal | +0.745 [-0.551, +2.055] | +9.890 [+8.852, +10.984] | +4.102 [+3.704, +4.498] | +17.388 [+15.291, +19.452] |
| sham | +0.000 [+0.000, +0.000] | +6.528 [+5.870, +7.172] | +4.102 [+3.704, +4.498] | +15.392 [+13.023, +17.746] |

## Twelve-bout energy audit

| Surcharge | Complete sets | Mapping | Fee in reversal | Fee in sham | Action in reversal | Action in sham |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 56216 | +38.649 [+38.051, +39.237] | +0.000 [+0.000, +0.000] | +0.000 [+0.000, +0.000] | -1.233 [-1.435, -1.033] | +7.059 [+6.375, +7.744] |
| 4 | 53397 | +38.732 [+37.654, +39.830] | +3.613 [+2.962, +4.296] | +3.563 [+2.915, +4.239] | -0.562 [-0.716, -0.420] | +3.459 [+2.818, +4.118] |

Units are reserve points over complete sets of six matched copies. Mapping compares ordinary sham with ordinary reversal. Fee compares waived with paid. Action compares ordinary with waived. Truncated sets cannot identify those contrasts. Their counts remain in the archive.
## Matched stay-or-leave accuracy
Acquisition accuracy was 66.819%. Each cell below gives survivor accuracy followed by alive-and-correct over the full assigned denominator, both in percent.

| Arm | Branch | 64 | 256 | 1,024 | 4,096 |
| --- | --- | --- | --- | --- | --- |
| H | reversal | 68.889 / 59.749 | 58.063 / 22.476 | 80.024 / 5.614 | 80.026 / 5.615 |
| H | sham | 70.883 / 65.130 | 71.390 / 60.205 | 71.400 / 60.145 | 71.401 / 60.142 |
| A | reversal | 68.312 / 57.924 | 55.480 / 20.946 | 78.945 / 4.104 | 78.945 / 4.104 |
| A | sham | 70.587 / 63.489 | 70.993 / 59.192 | 70.997 / 59.141 | 71.000 / 59.138 |
| D | reversal | 69.002 / 59.965 | 57.788 / 22.066 | 79.865 / 5.279 | 79.865 / 5.279 |
| D | sham | 70.964 / 65.348 | 71.487 / 60.361 | 71.498 / 60.301 | 71.500 / 60.297 |
| H1 | reversal | 69.533 / 58.207 | 55.571 / 19.190 | 79.328 / 3.901 | 79.328 / 3.901 |
| H1 | sham | 71.631 / 64.025 | 72.247 / 58.371 | 72.253 / 58.291 | 72.254 / 58.289 |
| K | reversal | 66.762 / 61.860 | 62.828 / 29.550 | 75.882 / 4.920 | 75.882 / 4.920 |
| K | sham | 68.730 / 66.751 | 68.852 / 66.650 | 68.872 / 66.669 | 68.872 / 66.669 |
| Y | reversal | 68.196 / 53.790 | 53.704 / 18.312 | 76.540 / 2.203 | 76.540 / 2.203 |
| Y | sham | 70.372 / 57.723 | 71.071 / 51.901 | 71.086 / 51.875 | 71.088 / 51.874 |
| G | reversal | 64.024 / 57.954 | 50.562 / 21.465 | 68.632 / 0.885 | 68.632 / 0.885 |
| G | sham | 67.925 / 63.781 | 68.761 / 61.687 | 68.773 / 61.658 | 68.773 / 61.658 |
| R | reversal | 64.806 / 59.100 | 55.229 / 24.128 | 70.209 / 1.938 | 70.209 / 1.938 |
| R | sham | 68.250 / 64.681 | 68.775 / 63.702 | 68.782 / 63.705 | 68.785 / 63.708 |

All results after the first miss are exploratory. See [the interpretation](NOTES.md) for the limits of these comparisons.
