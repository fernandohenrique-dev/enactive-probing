# Stage 14 · Learned exploration under finite reserves

[Approved design](DESIGN.md) · [Interpretation and audit](NOTES.md) · [Survival counts](survival.csv) · [Analysis](analyze.py)

128 independently trained controllers per variant, 256 held-out roots per controller, eight paired contexts. Every arm includes all 262,144 assigned lives, including deaths. Intervals use the same 10,000 whole-controller draws. Lifetime is expressed as a percentage of 4,096 bouts started alive. Differences are percentage points.

## Decision checks

| Measure | Criterion | Estimate | Lower | Upper | Individual-check |
|---|---|---|---|---|---|
| L minus Y | above 2 | 8.069 | 7.469 | 8.675 | Pass |
| L minus G | above 0 | -2.954 | -3.722 | -2.184 | Miss |
| Timing gain | above 0 | -0.130 | -0.190 | -0.073 | Miss |
| L minus E | above 0 | 8.008 | 6.884 | 9.149 | Pass |
| Reserve flip | above 0 | 42.352 | 39.111 | 45.672 | Pass |
| L minus P | above 0 | -1.166 | -2.238 | -0.077 | Miss |
| Price flip | above 0 | 43.459 | 39.870 | 47.085 | Pass |
| Retained evidence | above 0 | 0.552 | 0.444 | 0.660 | Pass |
| L minus R | above 0 | -5.160 | -5.947 | -4.370 | Miss |
| L minus S | above 0 | -4.068 | -4.843 | -3.296 | Miss |
| L minus R | above -2 | -5.160 | -5.947 | -4.370 | Miss |
| L minus S | above -2 | -4.068 | -4.843 | -3.296 | Miss |
| A→B | above 0 | 8.111 | 7.463 | 8.738 | Pass |
| B→A | above 0 | 8.027 | 7.421 | 8.653 | Pass |
| Direction gap | within ±5 | 0.084 | -0.279 | 0.442 | Inside |
| Discovery L minus R | above -5 | 3.101 | 2.621 | 3.594 | Pass |

Checks use unrounded bounds. The first three must all pass. Later mechanisms are exploratory after a failed gate. Discovery is true minus sham retained switching.

## Lifetime and energy per assigned life

L uses all inputs, Y exchanges schedules, G follows, E lacks direct reserve, P lacks direct price, R redirects in random slots, S balances scheduled sites. The 64 suffix denotes a frozen intermediate table. G also represents epoch zero. Area is the reserve sum divided by the full horizon. Quote includes all attempted base charges and surcharges. Loss is the magnitude clipped below zero at settlement.

| Arm | Bouts | Lifetime% | End% | Pre-pulse-deaths | Payoff-deaths | Area | Final | Quote | Debit | Payoff | Spill | Loss |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| L | 1849.563 | 45.155 | 42.824 | 58799 | 91084 | 107.340 | 106.481 | 3776.805 | 3776.770 | 7995.004 | 4241.210 | 1.457 |
| Y | 1519.048 | 37.086 | 34.772 | 78022 | 92969 | 88.598 | 86.463 | 3092.202 | 3092.044 | 6530.442 | 3481.476 | 1.541 |
| G | 1970.548 | 48.109 | 45.336 | 46050 | 97248 | 117.104 | 112.742 | 3941.097 | 3941.097 | 8609.721 | 4685.516 | 1.634 |
| E | 1521.540 | 37.147 | 35.009 | 78004 | 92365 | 89.518 | 87.049 | 3067.882 | 3067.709 | 6573.821 | 3548.608 | 1.545 |
| P | 1897.326 | 46.321 | 43.954 | 58360 | 88561 | 110.071 | 109.300 | 3878.168 | 3878.106 | 8202.610 | 4344.617 | 1.413 |
| R | 2060.922 | 50.315 | 47.595 | 45192 | 92185 | 122.296 | 118.097 | 4186.139 | 4186.131 | 8877.217 | 4702.534 | 1.544 |
| S | 2016.175 | 49.223 | 46.475 | 45612 | 94701 | 119.724 | 115.448 | 4063.861 | 4063.857 | 8737.990 | 4688.266 | 1.581 |
| L64 | 1757.446 | 42.906 | 40.596 | 65120 | 90603 | 101.924 | 100.947 | 3591.389 | 3591.288 | 7585.358 | 4022.574 | 1.452 |
| E64 | 1299.066 | 31.715 | 29.654 | 92233 | 92175 | 76.111 | 73.726 | 2635.388 | 2635.098 | 5585.094 | 3005.806 | 1.536 |
| P64 | 1792.172 | 43.754 | 41.422 | 65194 | 88364 | 103.886 | 102.998 | 3665.922 | 3665.804 | 7736.967 | 4097.575 | 1.410 |

## Lifetime by context

| Branch/reserve/price | L | Y | G | E | P | R | S | L64 | E64 | P64 |
|---|---|---|---|---|---|---|---|---|---|---|
| true/64/0 | 8.930 | 7.051 | 5.728 | 7.244 | 10.723 | 7.120 | 6.309 | 8.910 | 7.247 | 10.475 |
| true/64/4 | 5.060 | 4.345 | 5.728 | 4.403 | 4.714 | 6.903 | 6.230 | 4.632 | 3.361 | 4.207 |
| true/192/0 | 16.955 | 13.152 | 7.737 | 12.582 | 17.033 | 9.135 | 8.200 | 16.874 | 12.278 | 17.720 |
| true/192/4 | 9.649 | 7.097 | 7.737 | 7.488 | 8.507 | 8.871 | 8.106 | 9.282 | 6.057 | 8.309 |
| sham/64/0 | 71.661 | 59.811 | 89.176 | 43.158 | 89.476 | 90.996 | 90.096 | 70.988 | 46.994 | 84.620 |
| sham/64/4 | 65.644 | 47.511 | 89.176 | 51.504 | 59.935 | 90.889 | 90.050 | 55.645 | 34.968 | 50.459 |
| sham/192/0 | 96.631 | 91.728 | 89.794 | 89.198 | 98.464 | 94.357 | 92.409 | 96.866 | 90.426 | 98.252 |
| sham/192/4 | 86.712 | 65.994 | 89.794 | 81.598 | 81.719 | 94.253 | 92.385 | 80.054 | 52.392 | 75.992 |

## Redirects and proposal changes

The first four columns after the arm count attempts including fatal debits. Slots include exact matches and command-only changes in S. Redirects change marker. Rates per 1,000 bouts use pooled exposure or equal life weights.

| Arm | Neither | Marker-only | Command-only | Both | Slots | Redirects | Exhausted | No-redirect | Pooled | Equal | Surcharge | Ordinary-switches |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| L | 0 | 6109515 | 0 | 6122800 | 46.663 | 46.663 | 146703 | 12396 | 25.229 | 203.957 | 77.679 | 9.684 |
| Y | 0 | 4856270 | 0 | 4871265 | 37.108 | 37.108 | 90452 | 17167 | 24.428 | 254.693 | 54.106 | 6.948 |
| G | 0 | 0 | 0 | 0 | 0.000 | 0.000 | 0 | 262144 | 0.000 | 0.000 | 0.000 | 0.007 |
| E | 0 | 3927096 | 0 | 3935481 | 29.993 | 29.993 | 76383 | 39608 | 19.712 | 324.337 | 24.802 | 1.722 |
| P | 0 | 6253127 | 0 | 6261729 | 47.740 | 47.740 | 153055 | 10036 | 25.162 | 186.451 | 83.516 | 10.456 |
| R | 0 | 4226562 | 0 | 4214314 | 32.199 | 32.199 | 124767 | 10214 | 15.624 | 15.463 | 64.296 | 32.309 |
| S | 2063915 | 2068287 | 2061659 | 2064098 | 31.502 | 15.764 | 121831 | 20210 | 7.819 | 7.714 | 31.511 | 15.830 |
| L64 | 0 | 6027128 | 0 | 6036111 | 46.018 | 46.018 | 138565 | 13346 | 26.184 | 214.182 | 76.498 | 9.730 |
| E64 | 0 | 4199882 | 0 | 4210082 | 32.081 | 32.081 | 76488 | 38485 | 24.696 | 374.538 | 37.256 | 2.219 |
| P64 | 0 | 6202000 | 0 | 6209257 | 47.345 | 47.345 | 146551 | 9394 | 26.418 | 209.882 | 81.577 | 10.308 |

Y had 2,504,780 unused donor slots across 90,987 recipient lives. Donor schedules end at donor death. Only the recipient’s surviving opportunities can be used.

## Learning and occupancy

Eligible counts include every live decision with a token. Both-sampled, unseen and tie shares condition on eligibility. State counts include exhausted states and omit structurally masked bins. Always-redirect counts lives redirecting from bout one through exhaustion or earlier death.

| Arm | Eligible | Both-sampled% | Unseen% | Tie% | Occupied-controller-states | Untried-follow | Untried-redirect | Always-redirect |
|---|---|---|---|---|---|---|---|---|
| L | 121168830 | 98.532 | 1.291 | 1.291 | 14673 | 6018 | 3851 | 17346 |
| E | 232408991 | 99.825 | 0.152 | 0.152 | 2985 | 1149 | 654 | 79777 |
| P | 112275728 | 99.025 | 0.701 | 0.701 | 7993 | 2568 | 1605 | 12345 |
| L64 | 117327769 | 93.885 | 4.756 | 4.757 | 14861 | 7738 | 5229 | 11921 |
| E64 | 171160346 | 98.160 | 1.509 | 1.520 | 3518 | 1451 | 806 | 75715 |
| P64 | 105101125 | 96.652 | 2.839 | 2.840 | 7999 | 3319 | 2102 | 11048 |

## Revisit and retention

Each row partitions 131,072 lives. Discovery here requires a completed new-site probe on or after the boundary. Retention also requires initial old preference, final new preference and survival. Delay is measured from the boundary among completed revisits only.

| Arm | Branch | Dead-before-boundary | Dead-before-revisit | Dead-after-revisit | Live-other | Retained | No-revisit | Delay | Retained% |
|---|---|---|---|---|---|---|---|---|---|
| L | True | 18844 | 46951 | 57590 | 1610 | 6077 | 65795 | 19.340 | 4.636 |
| L | Sham | 18844 | 525 | 7129 | 104573 | 1 | 72726 | 28.461 | 0.001 |
| Y | True | 32341 | 53517 | 40208 | 1462 | 3544 | 85858 | 18.761 | 2.704 |
| Y | Sham | 34030 | 258 | 10637 | 86147 | 0 | 85153 | 28.981 | 0.000 |
| G | True | 10650 | 117068 | 1578 | 1772 | 4 | 127718 | 0.073 | 0.003 |
| G | Sham | 10650 | 36 | 3316 | 117070 | 0 | 127730 | 0.000 | 0.000 |
| E | True | 38335 | 61453 | 26095 | 1265 | 3924 | 99788 | 14.281 | 2.994 |
| E | Sham | 38335 | 194 | 5957 | 86586 | 0 | 103396 | 46.446 | 0.000 |
| P | True | 16090 | 45474 | 61799 | 1647 | 6062 | 61564 | 19.949 | 4.625 |
| P | Sham | 16090 | 536 | 6932 | 107514 | 0 | 68799 | 27.285 | 0.000 |
| R | True | 8037 | 8035 | 111518 | 1466 | 2016 | 16072 | 33.428 | 1.538 |
| R | Sham | 8037 | 26 | 1724 | 121281 | 4 | 8063 | 36.120 | 0.003 |
| S | True | 9219 | 33509 | 85935 | 1619 | 790 | 42728 | 50.820 | 0.603 |
| S | Sham | 9219 | 27 | 2404 | 119422 | 0 | 9246 | 71.868 | 0.000 |
| L64 | True | 22768 | 41193 | 59551 | 1535 | 6025 | 63961 | 20.867 | 4.597 |
| L64 | Sham | 22768 | 544 | 8899 | 98861 | 0 | 72786 | 26.858 | 0.000 |
| E64 | True | 47315 | 50945 | 28033 | 1267 | 3512 | 98260 | 12.074 | 2.679 |
| E64 | Sham | 47315 | 313 | 10487 | 72957 | 0 | 100315 | 39.998 | 0.000 |
| P64 | True | 20846 | 40757 | 61628 | 1598 | 6243 | 61603 | 20.682 | 4.763 |
| P64 | Sham | 20846 | 549 | 8932 | 100745 | 0 | 70785 | 26.107 | 0.000 |

## Read-only decisions at the currently controlled site

Counts cover survivors only. Matched accuracy balances the commands and outcomes. Live-correct uses every assigned life. Coverage is the mean minimum command count. Free new choice refers to the physical new marker in either branch.

| Arm | Bout | Living | Matched% | Live-correct% | Minority% | Majority% | Stay-food% | Leave-trap% | Free-new% | Coverage |
|---|---|---|---|---|---|---|---|---|---|---|
| E | 64 | 183038 | 69.964 | 48.851 | 55.624 | 84.304 | 48.470 | 91.459 | 9.712 | 4.538 |
| E | 256 | 129856 | 66.280 | 32.832 | 55.501 | 77.059 | 46.746 | 85.813 | 3.897 | 11.155 |
| E | 1024 | 91775 | 72.031 | 25.218 | 56.548 | 87.514 | 51.830 | 92.231 | 5.648 | 18.183 |
| E | 4096 | 91775 | 72.031 | 25.218 | 56.549 | 87.514 | 51.831 | 92.231 | 5.656 | 20.786 |
| E64 | 64 | 170930 | 70.222 | 45.788 | 56.255 | 84.189 | 48.992 | 91.453 | 10.597 | 4.671 |
| E64 | 256 | 110720 | 66.964 | 28.283 | 56.716 | 77.212 | 48.086 | 85.842 | 4.300 | 12.288 |
| E64 | 1024 | 77736 | 72.765 | 21.578 | 58.030 | 87.500 | 53.591 | 91.940 | 6.136 | 21.920 |
| E64 | 4096 | 77736 | 72.770 | 21.579 | 58.039 | 87.500 | 53.600 | 91.939 | 6.148 | 25.189 |
| G | 64 | 241442 | 65.991 | 60.779 | 50.008 | 81.973 | 37.453 | 94.528 | 4.914 | 1.229 |
| G | 256 | 172894 | 62.881 | 41.473 | 50.010 | 75.752 | 30.070 | 95.693 | 1.079 | 1.594 |
| G | 1024 | 118846 | 68.741 | 31.164 | 50.000 | 87.481 | 43.741 | 93.741 | 1.494 | 1.389 |
| G | 4096 | 118846 | 68.741 | 31.164 | 50.000 | 87.481 | 43.741 | 93.741 | 1.494 | 1.389 |
| L | 64 | 225590 | 70.603 | 60.758 | 56.052 | 85.153 | 49.873 | 91.332 | 8.093 | 4.423 |
| L | 256 | 149803 | 68.156 | 38.948 | 57.183 | 79.129 | 51.112 | 85.200 | 4.717 | 13.300 |
| L | 1024 | 112267 | 72.614 | 31.098 | 57.742 | 87.485 | 53.369 | 91.859 | 6.840 | 20.120 |
| L | 4096 | 112261 | 72.616 | 31.097 | 57.747 | 87.485 | 53.375 | 91.857 | 6.848 | 22.450 |
| L64 | 64 | 220224 | 70.528 | 59.249 | 55.990 | 85.065 | 49.641 | 91.414 | 7.816 | 4.253 |
| L64 | 256 | 142325 | 68.204 | 37.030 | 57.304 | 79.104 | 51.280 | 85.128 | 4.927 | 13.313 |
| L64 | 1024 | 106427 | 72.715 | 29.521 | 57.927 | 87.503 | 53.600 | 91.830 | 7.098 | 20.515 |
| L64 | 4096 | 106421 | 72.718 | 29.521 | 57.933 | 87.503 | 53.607 | 91.829 | 7.104 | 23.036 |
| P | 64 | 229776 | 70.468 | 61.767 | 55.750 | 85.186 | 49.551 | 91.385 | 7.319 | 4.157 |
| P | 256 | 153459 | 68.177 | 39.911 | 57.127 | 79.227 | 51.137 | 85.218 | 4.594 | 13.173 |
| P | 1024 | 115230 | 72.494 | 31.866 | 57.494 | 87.494 | 53.079 | 91.909 | 6.689 | 19.574 |
| P | 4096 | 115223 | 72.498 | 31.866 | 57.500 | 87.496 | 53.088 | 91.908 | 6.691 | 21.835 |
| P64 | 64 | 223190 | 70.503 | 60.026 | 55.839 | 85.167 | 49.621 | 91.385 | 7.236 | 4.153 |
| P64 | 256 | 144783 | 68.276 | 37.709 | 57.341 | 79.211 | 51.450 | 85.102 | 4.874 | 13.398 |
| P64 | 1024 | 108596 | 72.630 | 30.088 | 57.770 | 87.490 | 53.423 | 91.836 | 7.215 | 20.203 |
| P64 | 4096 | 108586 | 72.633 | 30.086 | 57.776 | 87.490 | 53.430 | 91.836 | 7.221 | 22.592 |
| R | 64 | 243459 | 66.548 | 61.804 | 50.123 | 82.972 | 39.451 | 93.644 | 2.997 | 1.278 |
| R | 256 | 178506 | 64.384 | 43.842 | 51.187 | 77.581 | 38.830 | 89.938 | 1.676 | 2.291 |
| R | 1024 | 124767 | 68.806 | 32.748 | 50.120 | 87.492 | 44.048 | 93.564 | 2.826 | 2.787 |
| R | 4096 | 124767 | 68.808 | 32.749 | 50.125 | 87.492 | 44.056 | 93.560 | 2.794 | 2.791 |
| S | 64 | 242514 | 67.694 | 62.624 | 52.917 | 82.470 | 42.200 | 93.187 | 3.974 | 1.477 |
| S | 256 | 175786 | 67.736 | 45.422 | 58.704 | 76.768 | 46.372 | 89.100 | 1.213 | 2.976 |
| S | 1024 | 121831 | 82.460 | 38.323 | 77.435 | 87.485 | 76.796 | 88.125 | 2.035 | 14.300 |
| S | 4096 | 121831 | 87.119 | 40.488 | 86.752 | 87.485 | 86.732 | 87.505 | 1.977 | 92.444 |
| Y | 64 | 199184 | 70.629 | 53.666 | 56.713 | 84.544 | 50.149 | 91.108 | 6.498 | 4.097 |
| Y | 256 | 129154 | 67.129 | 33.074 | 56.967 | 77.292 | 50.482 | 83.777 | 3.708 | 12.125 |
| Y | 1024 | 91160 | 72.913 | 25.355 | 58.354 | 87.471 | 54.194 | 91.631 | 5.493 | 19.585 |
| Y | 4096 | 91153 | 72.914 | 25.354 | 58.356 | 87.472 | 54.197 | 91.631 | 5.492 | 21.552 |

## First-action interventions

These protected diagnostic histories start the three futures on bout 33. F follows, X redirects, M redirects but suppresses the observation. Lifetime uses a 256-bout horizon. Conditional differences are descriptive.

| States | N | Redirect% | F | X | M | X−F | X−M |
|---|---|---|---|---|---|---|---|
| All | 262144 | 65.029 | 74.196 | 73.544 | 72.975 | -0.652 | 0.569 |
| Would follow | 91674 | 0.000 | 77.532 | 77.225 | 77.179 | -0.307 | 0.046 |
| Would redirect | 170470 | 100.000 | 72.402 | 71.564 | 70.715 | -0.837 | 0.850 |
| true/64/0 | 32768 | 65.967 | 57.150 | 56.447 | 55.761 | -0.703 | 0.686 |
| true/64/4 | 32768 | 51.773 | 45.795 | 44.523 | 43.258 | -1.272 | 1.265 |
| true/192/0 | 32768 | 76.358 | 81.039 | 80.914 | 80.955 | -0.125 | -0.040 |
| true/192/4 | 32768 | 68.094 | 64.097 | 63.669 | 63.671 | -0.428 | -0.002 |
| sham/64/0 | 32768 | 65.332 | 78.380 | 77.543 | 77.058 | -0.837 | 0.485 |
| sham/64/4 | 32768 | 50.726 | 76.811 | 75.144 | 72.938 | -1.667 | 2.206 |
| sham/192/0 | 32768 | 74.722 | 97.663 | 97.693 | 97.746 | 0.029 | -0.053 |
| sham/192/4 | 32768 | 67.261 | 92.631 | 92.419 | 92.416 | -0.212 | 0.003 |

## Complete paired estimates

Direction, context, reserve and price rows give L minus Y. Flip percentages change the indicated input from low to high at identical diagnostic histories. Timing gain is the within-controller and within-context covariance of the redirect decision and X minus F. Retained evidence weights X minus M by that decision over all diagnostic states.

| Measure | Estimate | Lower | Upper |
|---|---|---|---|
| Lifetime L | 45.155 | 44.401 | 45.908 |
| Lifetime Y | 37.086 | 36.342 | 37.850 |
| L minus Y | 8.069 | 7.469 | 8.675 |
| Lifetime G | 48.109 | 47.959 | 48.255 |
| L minus G | -2.954 | -3.722 | -2.184 |
| Lifetime E | 37.147 | 36.152 | 38.105 |
| L minus E | 8.008 | 6.884 | 9.149 |
| Lifetime P | 46.321 | 45.277 | 47.316 |
| L minus P | -1.166 | -2.238 | -0.077 |
| Lifetime R | 50.315 | 50.181 | 50.450 |
| L minus R | -5.160 | -5.947 | -4.370 |
| Lifetime S | 49.223 | 49.090 | 49.356 |
| L minus S | -4.068 | -4.843 | -3.296 |
| Lifetime L64 | 42.906 | 41.894 | 43.917 |
| L minus L64 | 2.249 | 1.476 | 3.047 |
| Lifetime E64 | 31.715 | 30.257 | 33.140 |
| L minus E64 | 13.440 | 11.946 | 14.905 |
| Lifetime P64 | 43.754 | 42.576 | 44.893 |
| L minus P64 | 1.401 | 0.131 | 2.700 |
| Exploratory True L minus G | 3.416 | 2.950 | 3.908 |
| Exploratory True L minus R | 2.142 | 1.638 | 2.665 |
| Exploratory True L minus S | 2.938 | 2.465 | 3.437 |
| Exploratory Sham L minus G | -9.323 | -10.665 | -7.979 |
| Exploratory Sham L minus R | -12.462 | -13.828 | -11.107 |
| Exploratory Sham L minus S | -11.073 | -12.429 | -9.729 |
| A→B | 8.111 | 7.463 | 8.738 |
| B→A | 8.027 | 7.421 | 8.653 |
| Direction gap | 0.084 | -0.279 | 0.442 |
| true/64/0 | 1.879 | 1.385 | 2.414 |
| true/64/4 | 0.716 | 0.453 | 0.993 |
| true/192/0 | 3.803 | 2.891 | 4.777 |
| true/192/4 | 2.552 | 1.990 | 3.139 |
| sham/64/0 | 11.850 | 9.762 | 13.897 |
| sham/64/4 | 18.133 | 15.455 | 20.719 |
| sham/192/0 | 4.903 | 4.372 | 5.409 |
| sham/192/4 | 20.718 | 18.376 | 23.016 |
| Reversal | 2.237 | 1.884 | 2.602 |
| Sham | 13.901 | 12.739 | 15.063 |
| Low reserve | 8.145 | 7.370 | 8.941 |
| High reserve | 7.994 | 7.359 | 8.637 |
| Free redirect | 5.609 | 5.003 | 6.181 |
| Paid redirect | 10.530 | 9.398 | 11.626 |
| Price × reserve | -4.722 | -6.387 | -3.026 |
| Discovery L minus R | 3.101 | 2.621 | 3.594 |
| Timing gain | -0.130 | -0.190 | -0.073 |
| Retained evidence | 0.552 | 0.444 | 0.660 |
| Reserve flip | 42.352 | 39.111 | 45.672 |
| Reserve follow to redirect | 27.756 | 25.098 | 30.531 |
| Reserve redirect to follow | 14.597 | 12.078 | 17.237 |
| Price flip | 43.459 | 39.870 | 47.085 |
| Price follow to redirect | 16.164 | 13.606 | 18.793 |
| Price redirect to follow | 27.295 | 23.818 | 30.774 |

Bootstrap PCG64 seed 142016. Linear percentile intervals. Supporting comparisons are pointwise.
