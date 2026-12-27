# Stage 15 · Does reserve history improve exploration timing?

[Interpretation and reproduction](NOTES.md) · [Approved design](DESIGN.md) · [Intervals](intervals.csv) · [Panel estimates](panels.csv) · [Windows](windows.csv) · [Survival](survival.csv)

128 independent panels, 32,768 held-out roots and eight contexts per root. Every arm retains 262,144 lives. T contributes 524,288 scheduled decisions including deaths. Paired 95% pointwise intervals use 10,000 whole-panel resamples with PCG64 seed 152016 and linear percentiles. Differences are percentage points.

## Equal-reserve lookups

Constructed paths end at 64 or 192. Each triplet holds price, alternative exposure and tokens fixed. The Q column is the change in redirect minus follow value. A tie follows.

| Code | Lookups | Redirect% | Ties | Unseen | Both-sampled |
|---|---|---|---|---|---|
| Decline | 2048 | 41.553 | 517 | 517 | 1284 |
| Stable | 2048 | 51.270 | 477 | 477 | 1531 |
| Recovery | 2048 | 44.189 | 582 | 582 | 1272 |

| Constructed | N | Disagree% | Follow→redirect% | Redirect→follow% | ΔQ |
|---|---|---|---|---|---|
| Decline→Stable | 2048 | 35.791 | 22.754 | 13.037 | 2.287 |
| Decline→Recovery | 2048 | 30.762 | 16.699 | 14.062 | 1.046 |
| Stable→Recovery | 2048 | 35.791 | 14.355 | 21.436 | -1.241 |

Natural snapshots use all three read-only lookups on every eligible T state. The support test below further requires both codes to occur in a matching group.

| Code | Lookups | Redirect% | Ties | Unseen | Both-sampled |
|---|---|---|---|---|---|
| Decline | 172978 | 39.729 | 880 | 879 | 171737 |
| Stable | 172978 | 37.718 | 879 | 879 | 170294 |
| Recovery | 172978 | 49.668 | 1400 | 1400 | 164513 |

| Natural | N | Disagree% | Follow→redirect% | Redirect→follow% | ΔQ |
|---|---|---|---|---|---|
| Decline→Stable | 172978 | 34.750 | 16.369 | 18.380 | 0.265 |
| Decline→Recovery | 172978 | 49.359 | 29.649 | 19.710 | 0.781 |
| Stable→Recovery | 172978 | 43.810 | 27.880 | 15.930 | 0.516 |

## Overlap and sensitivity

Overlap requires multiple observed codes at identical current reserve and other matched coordinates. Mixed requires different actions. Only the first gain column includes every assigned position. Directional denominators are 262,144 each. Other denominators are 524,288.

| Grouping | Eligible | Overlap | Mixed | Gain | On-overlap | On-mixed |
|---|---|---|---|---|---|---|
| Primary | 172978 | 68105 | 28632 | -0.003 | -0.026 | -0.061 |
| Exact tokens | 172978 | 8083 | 1359 | -0.000 | -0.020 | -0.120 |
| No cap | 156630 | 56741 | 26459 | -0.003 | -0.031 | -0.066 |
| A→B | 87044 | 22847 | 8648 | -0.006 | -0.074 | -0.195 |
| B→A | 85934 | 22588 | 8600 | -0.003 | -0.038 | -0.099 |

| Grouping | Pair | Supported | Share% | Panels |
|---|---|---|---|---|
| Primary | Decline→Stable | 30630 | 5.842 | 128 |
| Primary | Decline→Recovery | 21839 | 4.165 | 128 |
| Primary | Stable→Recovery | 28693 | 5.473 | 128 |
| Exact tokens | Decline→Stable | 2150 | 0.410 | 126 |
| Exact tokens | Decline→Recovery | 1256 | 0.240 | 118 |
| Exact tokens | Stable→Recovery | 4900 | 0.935 | 123 |
| No cap | Decline→Stable | 28592 | 5.453 | 128 |
| No cap | Decline→Recovery | 19771 | 3.771 | 128 |
| No cap | Stable→Recovery | 20393 | 3.890 | 128 |
| A→B | Decline→Stable | 9294 | 3.545 | 128 |
| A→B | Decline→Recovery | 6299 | 2.403 | 128 |
| A→B | Stable→Recovery | 9802 | 3.739 | 128 |
| B→A | Decline→Stable | 9156 | 3.493 | 128 |
| B→A | Decline→Recovery | 6197 | 2.364 | 128 |
| B→A | Stable→Recovery | 9805 | 3.740 | 128 |

| Primary-pair | N | Disagree% | Follow→redirect% | Redirect→follow% | ΔQ |
|---|---|---|---|---|---|
| Decline→Stable | 30630 | 26.347 | 15.446 | 10.901 | 0.470 |
| Decline→Recovery | 21839 | 54.242 | 26.361 | 27.881 | 0.220 |
| Stable→Recovery | 28693 | 39.212 | 29.659 | 9.553 | 0.905 |

## Decision opportunities

The last four percentages condition on eligibility. F follows, X redirects and M suppresses only the first evidence update after the same redirect. Timing, net and memory intervals below include every assignment.

| Group | Assigned | Dead | Exhausted | Incomplete | Eligible | Eligible% | Redirect% | F% | X% | M% |
|---|---|---|---|---|---|---|---|---|---|---|
| All | 524288 | 142034 | 209276 | 0 | 172978 | 32.993 | 38.003 | 64.196 | 63.410 | 63.288 |
| Reversal | 262144 | 92895 | 96631 | 0 | 72618 | 27.702 | 35.864 | 29.273 | 29.092 | 28.712 |
| Sham | 262144 | 49139 | 112645 | 0 | 100360 | 38.284 | 39.551 | 89.466 | 88.241 | 88.306 |
| b+12 | 262144 | 53866 | 97892 | 0 | 110386 | 42.109 | 39.097 | 59.905 | 59.187 | 59.004 |
| b+48 | 262144 | 88168 | 111384 | 0 | 62592 | 23.877 | 36.073 | 71.764 | 70.857 | 70.843 |
| Reversal b+12 | 131072 | 30957 | 48189 | 0 | 51926 | 39.616 | 36.487 | 27.166 | 27.004 | 26.619 |
| Reversal b+48 | 131072 | 61938 | 48442 | 0 | 20692 | 15.787 | 34.303 | 34.560 | 34.330 | 33.965 |
| Sham b+12 | 131072 | 22909 | 49703 | 0 | 58460 | 44.601 | 41.416 | 88.985 | 87.773 | 87.770 |
| Sham b+48 | 131072 | 26230 | 62942 | 0 | 41900 | 31.967 | 36.947 | 90.137 | 88.895 | 89.054 |

## Ordered checks

All later checks are exploratory after the first failed or inconclusive row. Pair rows measure disagreement as a percentage of supported snapshots. Timing, net and memory use 256 bouts. Whole-life differences use 4,096. Retained switching uses reversal minus sham.

| Order | Measure | Margin | Estimate | Lower | Upper | Check |
|---|---|---|---|---|---|---|
| 1 | Primary | >0 | -0.003 | -0.010 | 0.003 | Inconclusive |
| 2 | Decline→Stable | >5 | 26.347 | 23.097 | 29.942 | Pass |
| 2 | Decline→Recovery | >5 | 54.242 | 49.817 | 58.604 | Pass |
| 2 | Stable→Recovery | >5 | 39.212 | 32.989 | 45.829 | Pass |
| 3 | All net | >0 | -0.054 | -0.076 | -0.031 | Miss |
| 3 | All memory | >0 | 0.009 | -0.005 | 0.023 | Inconclusive |
| 4 | T minus B | >2 | 0.981 | -0.426 | 2.412 | Inconclusive |
| 4 | T minus L | >2 | -2.595 | -3.784 | -1.397 | Miss |
| 4 | T minus G | >0 | -6.206 | -7.185 | -5.238 | Miss |
| 4 | T minus R | >-2 | -8.311 | -9.296 | -7.341 | Miss |
| 4 | T minus S | >-2 | -7.260 | -8.242 | -6.295 | Miss |
| 5 | A→B | >0 | -0.006 | -0.015 | 0.002 | Inconclusive |
| 5 | B→A | >0 | -0.003 | -0.011 | 0.004 | Inconclusive |
| 5 | Direction gap | ±5 | -0.003 | -0.015 | 0.008 | Pass |
| 5 | Reversal T minus L | >-2 | -2.009 | -2.459 | -1.579 | Inconclusive |
| 5 | Sham T minus L | >-2 | -3.180 | -5.388 | -0.984 | Inconclusive |
| 5 | Retained T minus R | >-5 | 1.044 | 0.817 | 1.303 | Pass |

Primary timing gain in bouts with 95% interval **-0.0086 [-0.0256, 0.0083]**.

## Paired estimates

| Measure | Estimate | Lower | Upper |
|---|---|---|---|
| Primary | -0.003 | -0.010 | 0.003 |
| Exact tokens | -0.000 | -0.002 | 0.001 |
| No cap | -0.003 | -0.010 | 0.003 |
| A→B | -0.006 | -0.015 | 0.002 |
| B→A | -0.003 | -0.011 | 0.004 |
| Direction gap | -0.003 | -0.015 | 0.008 |
| Lifetime T | 42.138 | 41.175 | 43.085 |
| Lifetime Y | 34.540 | 33.907 | 35.204 |
| T minus Y | 7.599 | 6.866 | 8.314 |
| Lifetime G | 48.345 | 48.175 | 48.516 |
| T minus G | -6.206 | -7.185 | -5.238 |
| Lifetime B | 41.158 | 40.209 | 42.104 |
| T minus B | 0.981 | -0.426 | 2.412 |
| Lifetime L | 44.733 | 43.831 | 45.570 |
| T minus L | -2.595 | -3.784 | -1.397 |
| Lifetime R | 50.449 | 50.285 | 50.613 |
| T minus R | -8.311 | -9.296 | -7.341 |
| Lifetime S | 49.398 | 49.238 | 49.557 |
| T minus S | -7.260 | -8.242 | -6.295 |
| Lifetime N | 43.737 | 42.699 | 44.749 |
| T minus N | -1.598 | -2.729 | -0.459 |
| Lifetime T64 | 40.292 | 39.268 | 41.300 |
| T minus T64 | 1.846 | 1.137 | 2.585 |
| Lifetime B64 | 38.994 | 37.863 | 40.125 |
| T minus B64 | 3.144 | 1.601 | 4.691 |
| Lifetime L64 | 43.112 | 42.017 | 44.181 |
| T minus L64 | -0.974 | -2.311 | 0.388 |
| Lifetime N64 | 41.407 | 40.257 | 42.558 |
| T minus N64 | 0.732 | -0.573 | 2.037 |
| Reversal T minus G | 1.297 | 1.057 | 1.566 |
| Reversal T minus B | 0.396 | 0.107 | 0.687 |
| Reversal T minus L | -2.009 | -2.459 | -1.579 |
| Reversal T minus R | -0.102 | -0.362 | 0.180 |
| Reversal T minus S | 0.821 | 0.570 | 1.102 |
| Reversal T minus N | -0.185 | -0.381 | 0.015 |
| Sham T minus G | -13.710 | -15.583 | -11.864 |
| Sham T minus B | 1.565 | -1.118 | 4.291 |
| Sham T minus L | -3.180 | -5.388 | -0.984 |
| Sham T minus R | -16.520 | -18.389 | -14.674 |
| Sham T minus S | -15.341 | -17.211 | -13.504 |
| Sham T minus N | -3.012 | -5.140 | -0.856 |
| Retained T minus R | 1.044 | 0.817 | 1.303 |
| All gain | -0.003 | -0.010 | 0.003 |
| All net | -0.054 | -0.076 | -0.031 |
| All memory | 0.009 | -0.005 | 0.023 |
| Reversal gain | 0.002 | -0.003 | 0.008 |
| Reversal net | -0.014 | -0.044 | 0.016 |
| Reversal memory | 0.040 | 0.021 | 0.060 |
| Sham gain | -0.009 | -0.021 | 0.004 |
| Sham net | -0.093 | -0.130 | -0.057 |
| Sham memory | -0.022 | -0.046 | 0.001 |
| b+12 gain | -0.004 | -0.014 | 0.006 |
| b+12 net | -0.057 | -0.089 | -0.026 |
| b+12 memory | 0.020 | -0.001 | 0.041 |
| b+48 gain | -0.003 | -0.011 | 0.005 |
| b+48 net | -0.051 | -0.076 | -0.026 |
| b+48 memory | -0.002 | -0.019 | 0.015 |
| Reversal b+12 gain | -0.000 | -0.009 | 0.008 |
| Reversal b+12 net | -0.011 | -0.056 | 0.034 |
| Reversal b+12 memory | 0.058 | 0.026 | 0.090 |
| Reversal b+48 gain | 0.004 | -0.002 | 0.011 |
| Reversal b+48 net | -0.017 | -0.049 | 0.014 |
| Reversal b+48 memory | 0.023 | 0.003 | 0.043 |
| Sham b+12 gain | -0.008 | -0.026 | 0.011 |
| Sham b+12 net | -0.103 | -0.154 | -0.053 |
| Sham b+12 memory | -0.018 | -0.051 | 0.016 |
| Sham b+48 gain | -0.010 | -0.025 | 0.004 |
| Sham b+48 net | -0.084 | -0.123 | -0.044 |
| Sham b+48 memory | -0.027 | -0.052 | -0.002 |
| Decline→Stable | 26.347 | 23.097 | 29.942 |
| Decline→Recovery | 54.242 | 49.817 | 58.604 |
| Stable→Recovery | 39.212 | 32.989 | 45.829 |

## Natural windows

Each row below uses all assigned positions for that branch. The final column is conditional on eligibility.

| Branch | Assigned | Eligible | Decline% | Stable% | Recovery% | Decline-if-eligible% |
|---|---|---|---|---|---|---|
| Reversal | 262144 | 72618 | 18.744 | 4.575 | 4.383 | 67.664 |
| Sham | 262144 | 100360 | 13.560 | 12.449 | 12.276 | 35.418 |

First table counts all assigned positions. The second table averages eligible 12-bout windows. Controlled is the fraction of ordinary choices at the controlled marker among windows with an ordinary probe. Error is the reconstructed pre-feedback squared error. Cap includes the starting point.

| Branch | Price | Offset | Assigned | Dead | Exhausted | Incomplete | Decline | Stable | Recovery |
|---|---|---|---|---|---|---|---|---|---|
| Reversal | 0 | 12 | 65536 | 9260 | 36115 | 0 | 12834 | 3081 | 4246 |
| Reversal | 0 | 48 | 65536 | 18841 | 38033 | 0 | 3961 | 1547 | 3154 |
| Reversal | 4 | 12 | 65536 | 21697 | 12074 | 0 | 24460 | 5080 | 2225 |
| Reversal | 4 | 48 | 65536 | 43097 | 10409 | 0 | 7881 | 2284 | 1865 |
| Sham | 0 | 12 | 65536 | 7246 | 36670 | 0 | 8782 | 5120 | 7718 |
| Sham | 0 | 48 | 65536 | 8228 | 44443 | 0 | 4895 | 3339 | 4631 |
| Sham | 4 | 12 | 65536 | 15663 | 13033 | 0 | 12649 | 13160 | 11031 |
| Sham | 4 | 48 | 65536 | 18002 | 18499 | 0 | 9220 | 11015 | 8800 |

| Branch | Price | Offset | Base | Fee | Pay | Spill | Redirects | Δ | Range | Movement | Δ1 | Δ2 | Cap% | Ordinary% | Controlled% | Error |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Reversal | 0 | 12 | 24.000 | 0.000 | 8.853 | 0.932 | 6.969 | -16.079 | 38.208 | 73.615 | -9.580 | -6.499 | 7.634 | 73.062 | 5.541 | 0.300 |
| Reversal | 0 | 48 | 24.000 | 0.000 | 21.896 | 1.622 | 6.589 | -3.726 | 36.951 | 75.465 | -2.107 | -1.619 | 7.977 | 73.863 | 17.052 | 0.265 |
| Reversal | 4 | 12 | 24.000 | 12.747 | 7.291 | 0.766 | 3.187 | -30.222 | 44.916 | 85.053 | -16.151 | -14.071 | 7.008 | 95.486 | 2.931 | 0.337 |
| Reversal | 4 | 48 | 24.000 | 9.405 | 14.201 | 0.185 | 2.351 | -19.389 | 40.381 | 83.251 | -9.010 | -10.379 | 1.288 | 96.284 | 8.945 | 0.314 |
| Sham | 0 | 12 | 24.000 | 0.000 | 25.523 | 3.087 | 7.062 | -1.564 | 32.551 | 67.762 | -0.736 | -0.828 | 11.092 | 74.981 | 96.739 | 0.193 |
| Sham | 0 | 48 | 24.000 | 0.000 | 27.607 | 4.576 | 6.424 | -0.969 | 32.022 | 68.555 | -0.343 | -0.626 | 15.709 | 81.259 | 98.152 | 0.185 |
| Sham | 4 | 12 | 24.000 | 14.583 | 38.833 | 2.954 | 3.646 | -2.704 | 34.459 | 78.807 | -1.574 | -1.130 | 9.813 | 96.281 | 98.004 | 0.154 |
| Sham | 4 | 48 | 24.000 | 13.371 | 39.605 | 3.805 | 3.343 | -1.571 | 33.455 | 77.946 | -0.641 | -0.930 | 12.754 | 97.200 | 99.009 | 0.152 |

Identical T paths with the paid surcharge added back. The independently trained N policy also changes the paths it samples.

| Price | T-code | Adjusted-decline | Adjusted-stable | Adjusted-recovery |
|---|---|---|---|---|
| 0 | Decline | 30472 | 0 | 0 |
| 0 | Stable | 0 | 13087 | 0 |
| 0 | Recovery | 0 | 0 | 19749 |
| 4 | Decline | 40031 | 8699 | 5480 |
| 4 | Stable | 0 | 12025 | 19514 |
| 4 | Recovery | 0 | 0 | 23921 |

| Stable | N | Cap% | Mean-range | Mean-movement |
|---|---|---|---|---|
| Opposing halves | 29121 | 14.206 | 25.725 | 74.698 |
| Other | 15505 | 24.618 | 19.988 | 64.336 |

## Lifetime and energy per assigned life

T uses reserve history, Y exchanges T schedules, G follows, B uses matched error, L uses the original encoding, N adds back the surcharge, R redirects in random slots, S balances scheduled sites. The 64 suffix denotes a frozen intermediate table. G also represents epoch zero. Area is the reserve sum divided by the full horizon. Quote includes all attempted base charges and surcharges. Loss is the magnitude clipped below zero at settlement.

| Arm | Bouts | Lifetime% | End% | Pre-pulse-deaths | Payoff-deaths | Area | Final | Quote | Debit | Payoff | Spill | Loss |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| T | 1725.992 | 42.138 | 39.816 | 62204 | 95566 | 99.476 | 99.057 | 3541.903 | 3541.879 | 7428.190 | 3916.778 | 1.524 |
| Y | 1414.745 | 34.540 | 32.296 | 82933 | 94549 | 82.065 | 80.351 | 2892.973 | 2892.779 | 6055.423 | 3211.846 | 1.553 |
| G | 1980.206 | 48.345 | 45.560 | 45896 | 96814 | 117.689 | 113.344 | 3960.411 | 3960.411 | 8654.676 | 4710.533 | 1.613 |
| B | 1685.814 | 41.158 | 38.852 | 64219 | 96077 | 97.052 | 96.652 | 3463.088 | 3463.060 | 7248.901 | 3818.715 | 1.526 |
| L | 1832.267 | 44.733 | 42.414 | 60171 | 90787 | 106.350 | 105.525 | 3740.406 | 3740.362 | 7919.187 | 4202.751 | 1.451 |
| R | 2066.411 | 50.449 | 47.725 | 45440 | 91597 | 122.630 | 118.474 | 4197.294 | 4197.287 | 8904.254 | 4718.016 | 1.523 |
| S | 2023.347 | 49.398 | 46.638 | 46450 | 93436 | 120.154 | 115.906 | 4078.308 | 4078.303 | 8771.610 | 4706.953 | 1.552 |
| N | 1791.451 | 43.737 | 41.421 | 59679 | 93882 | 103.403 | 103.045 | 3673.139 | 3673.114 | 7718.718 | 4072.059 | 1.500 |
| T64 | 1650.361 | 40.292 | 38.024 | 66761 | 95705 | 95.183 | 94.593 | 3387.936 | 3387.877 | 7096.210 | 3743.266 | 1.526 |
| B64 | 1597.201 | 38.994 | 36.747 | 69569 | 96245 | 92.000 | 91.424 | 3283.503 | 3283.426 | 6859.872 | 3614.550 | 1.529 |
| L64 | 1765.888 | 43.112 | 40.836 | 64558 | 90537 | 102.465 | 101.588 | 3609.515 | 3609.416 | 7625.420 | 4043.876 | 1.460 |
| N64 | 1696.025 | 41.407 | 39.130 | 66239 | 93328 | 97.883 | 97.346 | 3481.550 | 3481.466 | 7297.154 | 3847.834 | 1.492 |

## Lifetime by context

| Branch/reserve/price | T | Y | G | B | L | R | S | N | T64 | B64 | L64 | N64 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| true/64/0 | 7.955 | 6.631 | 5.731 | 7.387 | 8.511 | 7.183 | 6.255 | 7.955 | 7.764 | 7.229 | 8.685 | 7.764 |
| true/64/4 | 3.733 | 3.853 | 5.731 | 3.747 | 4.978 | 6.972 | 6.168 | 4.346 | 3.480 | 3.470 | 4.762 | 4.059 |
| true/192/0 | 13.004 | 12.219 | 7.553 | 12.362 | 17.143 | 9.132 | 8.073 | 13.004 | 13.829 | 13.454 | 17.863 | 13.829 |
| true/192/4 | 7.063 | 6.263 | 7.553 | 6.674 | 9.159 | 8.878 | 7.974 | 7.188 | 6.996 | 6.697 | 9.289 | 7.027 |
| sham/64/0 | 75.297 | 57.114 | 89.773 | 70.023 | 71.576 | 91.331 | 90.548 | 75.297 | 70.462 | 62.944 | 71.062 | 70.462 |
| sham/64/4 | 52.865 | 42.109 | 89.773 | 55.595 | 63.450 | 91.229 | 90.489 | 62.110 | 45.759 | 48.557 | 55.701 | 54.158 |
| sham/192/0 | 97.379 | 92.651 | 90.323 | 96.207 | 96.663 | 94.474 | 92.856 | 97.379 | 97.263 | 96.779 | 96.765 | 97.263 |
| sham/192/4 | 79.811 | 55.477 | 90.323 | 77.265 | 86.385 | 94.397 | 92.822 | 82.613 | 76.784 | 72.823 | 80.772 | 76.694 |

## Redirects and proposal changes

The first four columns after the arm count attempts including fatal debits. Slots include exact matches and command-only changes in S. Redirects change marker. Rates per 1,000 bouts use pooled exposure or equal life weights.

| Arm | Neither | Marker-only | Command-only | Both | Slots | Redirects | Exhausted | No-redirect | Pooled | Equal | Surcharge | Ordinary-switches |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| T | 0 | 6756266 | 0 | 6749964 | 51.522 | 51.522 | 164802 | 2016 | 29.851 | 226.750 | 89.919 | 11.882 |
| Y | 0 | 5447739 | 0 | 5439743 | 41.532 | 41.532 | 103048 | 3024 | 29.357 | 295.706 | 63.484 | 8.549 |
| G | 0 | 0 | 0 | 0 | 0.000 | 0.000 | 0 | 262144 | 0.000 | 0.000 | 0.000 | 0.005 |
| B | 0 | 6758638 | 0 | 6751382 | 51.537 | 51.537 | 162556 | 1564 | 30.571 | 239.662 | 91.459 | 11.959 |
| L | 0 | 6087082 | 0 | 6080822 | 46.417 | 46.417 | 144951 | 11590 | 25.333 | 207.910 | 75.872 | 9.628 |
| R | 0 | 4231904 | 0 | 4231219 | 32.284 | 32.284 | 125107 | 9586 | 15.623 | 15.502 | 64.472 | 32.408 |
| S | 2069555 | 2073183 | 2071107 | 2073092 | 31.612 | 15.817 | 122258 | 19402 | 7.817 | 7.761 | 31.614 | 15.886 |
| N | 0 | 6765440 | 0 | 6761570 | 51.601 | 51.601 | 168308 | 2191 | 28.804 | 217.795 | 90.236 | 12.136 |
| T64 | 0 | 6591969 | 0 | 6585119 | 50.267 | 50.267 | 155602 | 2848 | 30.458 | 247.786 | 87.214 | 11.788 |
| B64 | 0 | 6596785 | 0 | 6598414 | 50.336 | 50.336 | 152529 | 2210 | 31.515 | 262.225 | 89.101 | 11.473 |
| L64 | 0 | 6032733 | 0 | 6021868 | 45.985 | 45.985 | 137665 | 12779 | 26.041 | 216.743 | 77.740 | 9.777 |
| N64 | 0 | 6668478 | 0 | 6658400 | 50.838 | 50.838 | 158887 | 2616 | 29.975 | 239.364 | 89.499 | 11.978 |

Y had 2,618,748 unused donor slots across 98,627 recipient lives. Donor schedules end at donor death. Only the recipient’s surviving opportunities can be used.

## Learning and occupancy

Eligible counts include every live decision with a token. Both-sampled, unseen and tie shares condition on eligibility. State counts include exhausted states. Always-redirect counts lives redirecting from bout one through exhaustion or earlier death.

| Arm | Eligible | Both-sampled% | Unseen% | Tie% | Occupied-controller-states | Untried-follow | Untried-redirect | Always-redirect |
|---|---|---|---|---|---|---|---|---|
| T | 46093839 | 97.306 | 2.269 | 2.269 | 13869 | 6477 | 4656 | 13921 |
| B | 39038202 | 96.708 | 2.953 | 2.954 | 13803 | 6670 | 4736 | 18087 |
| L | 123119058 | 98.587 | 1.194 | 1.194 | 14749 | 6034 | 3859 | 17797 |
| N | 49887872 | 97.642 | 2.059 | 2.059 | 13880 | 6473 | 4658 | 13972 |
| T64 | 48892934 | 93.086 | 5.215 | 5.216 | 13983 | 7427 | 5714 | 13169 |
| B64 | 40837992 | 90.565 | 6.620 | 6.621 | 13964 | 7851 | 5905 | 15579 |
| L64 | 119959554 | 93.656 | 5.258 | 5.258 | 14926 | 7867 | 5279 | 12800 |
| N64 | 48860116 | 93.056 | 4.945 | 4.946 | 14059 | 7442 | 5773 | 11585 |

## Revisit and retention

Each row partitions 131,072 lives. Discovery here requires a completed new-site probe on or after the boundary. Retention also requires initial old preference, final new preference and survival. Delay is measured from the boundary among completed revisits only.

| Arm | Branch | Dead-before-boundary | Dead-before-revisit | Dead-after-revisit | Live-other | Retained | No-revisit | Delay | Retained% |
|---|---|---|---|---|---|---|---|---|---|
| T | True | 21469 | 50355 | 54292 | 1538 | 3418 | 71824 | 11.460 | 2.608 |
| T | Sham | 21469 | 630 | 9555 | 99418 | 0 | 69678 | 15.168 | 0.000 |
| Y | True | 35903 | 51143 | 39677 | 1353 | 2996 | 87046 | 12.062 | 2.286 |
| Y | Sham | 39006 | 323 | 11430 | 80313 | 0 | 83913 | 14.224 | 0.000 |
| G | True | 10010 | 117830 | 1620 | 1608 | 4 | 127840 | 0.010 | 0.003 |
| G | Sham | 10010 | 24 | 3216 | 117822 | 0 | 127848 | 0.002 | 0.000 |
| B | True | 23291 | 53379 | 49900 | 1469 | 3033 | 76670 | 10.623 | 2.314 |
| B | Sham | 23291 | 683 | 9752 | 97346 | 0 | 69568 | 14.896 | 0.000 |
| L | True | 19693 | 47180 | 56747 | 1531 | 5921 | 66873 | 19.588 | 4.517 |
| L | Sham | 19693 | 524 | 7121 | 103734 | 0 | 74057 | 29.092 | 0.000 |
| R | True | 7719 | 8182 | 111658 | 1464 | 2049 | 15901 | 33.109 | 1.563 |
| R | Sham | 7719 | 16 | 1743 | 121594 | 0 | 7735 | 35.922 | 0.000 |
| S | True | 8681 | 34357 | 85790 | 1539 | 705 | 43038 | 50.607 | 0.538 |
| S | Sham | 8681 | 26 | 2351 | 120002 | 12 | 8707 | 72.360 | 0.009 |
| N | True | 19264 | 51122 | 55588 | 1579 | 3519 | 70386 | 12.040 | 2.685 |
| N | Sham | 19264 | 618 | 7705 | 103485 | 0 | 68160 | 15.626 | 0.000 |
| T64 | True | 25878 | 45495 | 54462 | 1531 | 3706 | 71373 | 11.105 | 2.827 |
| T64 | Sham | 25878 | 586 | 10167 | 94441 | 0 | 70320 | 14.325 | 0.000 |
| B64 | True | 28339 | 46105 | 51697 | 1456 | 3475 | 74444 | 11.530 | 2.651 |
| B64 | Sham | 28339 | 640 | 10694 | 91399 | 0 | 70344 | 13.766 | 0.000 |
| L64 | True | 23186 | 41286 | 58702 | 1496 | 6402 | 64472 | 19.363 | 4.884 |
| L64 | Sham | 23186 | 477 | 8258 | 99151 | 0 | 72361 | 28.881 | 0.000 |
| N64 | True | 24073 | 45601 | 56044 | 1533 | 3821 | 69674 | 10.624 | 2.915 |
| N64 | Sham | 24073 | 577 | 9199 | 97223 | 0 | 68171 | 14.502 | 0.000 |

## Read-only decisions at the currently controlled site

Counts cover survivors only. Matched accuracy balances the commands and outcomes. Live-correct uses every assigned life. Coverage is the mean minimum command count. Free new choice refers to the physical new marker in either branch.

| Arm | Bout | Living | Matched% | Live-correct% | Minority% | Majority% | Stay-food% | Leave-trap% | Free-new% | Coverage |
|---|---|---|---|---|---|---|---|---|---|---|
| A | 0 | 32768 | 66.846 | 66.846 | 50.004 | 83.689 | 39.312 | 94.381 | 10.124 | 0.994 |
| B | 64 | 221901 | 71.625 | 60.629 | 57.874 | 85.376 | 52.566 | 90.684 | 8.524 | 5.167 |
| B | 256 | 135054 | 67.922 | 34.993 | 57.390 | 78.454 | 52.601 | 83.243 | 3.115 | 15.498 |
| B | 1024 | 101848 | 73.206 | 28.442 | 58.917 | 87.495 | 54.832 | 91.580 | 4.422 | 22.560 |
| B | 4096 | 101848 | 73.206 | 28.442 | 58.918 | 87.495 | 54.833 | 91.580 | 4.420 | 25.361 |
| B64 | 64 | 212521 | 71.695 | 58.123 | 58.027 | 85.363 | 52.710 | 90.680 | 8.050 | 5.024 |
| B64 | 256 | 128211 | 68.191 | 33.351 | 57.891 | 78.492 | 53.097 | 83.286 | 3.573 | 15.730 |
| B64 | 1024 | 96331 | 73.388 | 26.968 | 59.284 | 87.493 | 55.296 | 91.480 | 5.118 | 23.338 |
| B64 | 4096 | 96330 | 73.389 | 26.968 | 59.285 | 87.493 | 55.297 | 91.481 | 5.119 | 26.097 |
| G | 64 | 242092 | 66.053 | 61.000 | 50.007 | 82.098 | 37.569 | 94.536 | 4.576 | 1.228 |
| G | 256 | 174094 | 62.862 | 41.748 | 50.010 | 75.714 | 30.016 | 95.708 | 0.972 | 1.617 |
| G | 1024 | 119434 | 68.749 | 31.322 | 50.000 | 87.497 | 43.749 | 93.749 | 1.350 | 1.399 |
| G | 4096 | 119434 | 68.749 | 31.322 | 50.000 | 87.497 | 43.749 | 93.749 | 1.350 | 1.399 |
| L | 64 | 223766 | 70.642 | 60.300 | 56.139 | 85.144 | 50.016 | 91.267 | 8.519 | 4.506 |
| L | 256 | 148520 | 68.096 | 38.581 | 57.183 | 79.010 | 51.123 | 85.069 | 4.627 | 13.433 |
| L | 1024 | 111190 | 72.665 | 30.821 | 57.833 | 87.498 | 53.493 | 91.837 | 6.693 | 20.520 |
| L | 4096 | 111186 | 72.668 | 30.821 | 57.838 | 87.498 | 53.499 | 91.837 | 6.702 | 23.175 |
| L64 | 64 | 218217 | 70.531 | 58.712 | 55.954 | 85.107 | 49.726 | 91.335 | 7.775 | 4.274 |
| L64 | 256 | 142684 | 68.275 | 37.162 | 57.342 | 79.209 | 51.418 | 85.133 | 5.070 | 13.364 |
| L64 | 1024 | 107054 | 72.718 | 29.697 | 57.935 | 87.502 | 53.624 | 91.813 | 7.377 | 20.507 |
| L64 | 4096 | 107049 | 72.722 | 29.697 | 57.942 | 87.502 | 53.631 | 91.813 | 7.378 | 23.150 |
| N | 64 | 226736 | 71.471 | 61.818 | 57.532 | 85.410 | 52.154 | 90.789 | 8.315 | 5.001 |
| N | 256 | 143680 | 67.929 | 37.232 | 57.195 | 78.663 | 52.196 | 83.662 | 3.306 | 15.068 |
| N | 1024 | 108583 | 72.963 | 30.222 | 58.437 | 87.490 | 54.300 | 91.626 | 4.694 | 21.976 |
| N | 4096 | 108583 | 72.964 | 30.223 | 58.438 | 87.490 | 54.300 | 91.628 | 4.695 | 24.731 |
| N64 | 64 | 219217 | 71.560 | 59.842 | 57.614 | 85.506 | 52.300 | 90.821 | 7.801 | 4.890 |
| N64 | 256 | 136142 | 68.127 | 35.381 | 57.590 | 78.664 | 52.693 | 83.561 | 3.626 | 15.151 |
| N64 | 1024 | 102578 | 73.112 | 28.609 | 58.713 | 87.511 | 54.671 | 91.553 | 5.217 | 21.881 |
| N64 | 4096 | 102577 | 73.113 | 28.609 | 58.714 | 87.512 | 54.671 | 91.555 | 5.219 | 24.437 |
| R | 64 | 243916 | 66.583 | 61.953 | 50.127 | 83.039 | 39.445 | 93.720 | 2.903 | 1.273 |
| R | 256 | 179219 | 64.407 | 44.033 | 51.198 | 77.616 | 38.877 | 89.937 | 1.644 | 2.319 |
| R | 1024 | 125107 | 68.797 | 32.833 | 50.098 | 87.497 | 44.054 | 93.540 | 2.866 | 2.999 |
| R | 4096 | 125107 | 68.802 | 32.835 | 50.106 | 87.499 | 44.065 | 93.539 | 2.808 | 3.007 |
| S | 64 | 243009 | 67.786 | 62.838 | 53.010 | 82.562 | 42.369 | 93.203 | 3.749 | 1.483 |
| S | 256 | 176822 | 67.742 | 45.693 | 58.685 | 76.798 | 46.437 | 89.046 | 1.137 | 3.049 |
| S | 1024 | 122258 | 82.385 | 38.423 | 77.281 | 87.490 | 76.612 | 88.158 | 1.891 | 14.950 |
| S | 4096 | 122258 | 87.126 | 40.633 | 86.762 | 87.490 | 86.754 | 87.497 | 1.845 | 97.744 |
| T | 64 | 224556 | 71.600 | 61.333 | 57.741 | 85.459 | 52.445 | 90.755 | 8.278 | 5.056 |
| T | 256 | 138356 | 67.957 | 35.867 | 57.373 | 78.542 | 52.496 | 83.419 | 3.315 | 15.409 |
| T | 1024 | 104374 | 73.142 | 29.122 | 58.785 | 87.500 | 54.702 | 91.583 | 4.744 | 22.333 |
| T | 4096 | 104374 | 73.143 | 29.122 | 58.787 | 87.500 | 54.703 | 91.584 | 4.748 | 25.047 |
| T64 | 64 | 216671 | 71.661 | 59.230 | 57.811 | 85.511 | 52.546 | 90.776 | 7.829 | 4.956 |
| T64 | 256 | 132456 | 68.080 | 34.399 | 57.654 | 78.505 | 52.758 | 83.401 | 3.626 | 15.441 |
| T64 | 1024 | 99678 | 73.228 | 27.844 | 58.950 | 87.505 | 54.920 | 91.535 | 5.248 | 22.646 |
| T64 | 4096 | 99678 | 73.229 | 27.845 | 58.952 | 87.505 | 54.921 | 91.536 | 5.254 | 25.256 |
| Y | 64 | 192356 | 71.604 | 52.542 | 57.936 | 85.272 | 52.650 | 90.558 | 6.094 | 4.662 |
| Y | 256 | 119858 | 66.863 | 30.571 | 57.018 | 76.708 | 51.479 | 82.247 | 3.409 | 13.653 |
| Y | 1024 | 84663 | 73.206 | 23.643 | 58.924 | 87.488 | 54.991 | 91.421 | 5.132 | 20.620 |
| Y | 4096 | 84662 | 73.207 | 23.643 | 58.925 | 87.489 | 54.992 | 91.422 | 5.137 | 22.763 |

## Early costs and censoring

Early covers attempts 1–12. Unused is the mean number of unspent tokens at termination. Death before a checkpoint excludes death on that decision.

| Arm | Early-slots | Early-deaths | Unused | Dead-before-b+12 | Dead-before-b+48 |
|---|---|---|---|---|---|
| T | 1990042 | 5722 | 12.478 | 53866 | 88168 |
| Y | 1984420 | 8220 | 22.468 | 82079 | 104242 |
| G | 0 | 2352 | 64.000 | 21670 | 29796 |
| B | 2056776 | 5970 | 12.463 | 58062 | 91971 |
| L | 1783493 | 4634 | 17.583 | 48128 | 76894 |
| R | 49362 | 2313 | 31.716 | 16733 | 24757 |
| S | 49362 | 2310 | 32.388 | 18823 | 26843 |
| N | 1970429 | 5588 | 12.399 | 48700 | 82809 |
| T64 | 1880518 | 6903 | 13.733 | 62469 | 94872 |
| B64 | 1945609 | 4704 | 13.664 | 68031 | 99964 |
| L64 | 1655745 | 4163 | 18.015 | 55186 | 83658 |
| N64 | 1853481 | 5051 | 13.162 | 58292 | 91215 |

All tables use the approved allocation. See [full-precision estimates](intervals.csv) for decisions near a threshold.
