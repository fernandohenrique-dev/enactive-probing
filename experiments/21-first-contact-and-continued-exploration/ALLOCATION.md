# Stage 21 allocation and off-sample validation

Design version `772537f` received written approval in `9d74af6`. The original 128 frozen epoch-256 panels were restored from the published Stage 20 input bundle and matched both the Stage 18 manifest and the historical raw and compressed digests. The retrospective immediate-contact outcome comparison remains outside this run.

For panel i from 0 through 127 and within-panel index j from 0 through 255 the root is 40,000,000 + 256i + j. The independent assignment shuffle uses 44,000,000 + i and balances 64 roots per old physical marker × polarity cell. The off-sample benchmark used 50,000,000 through 50,000,255 with assignment key 54,000,000. Unit fixtures use 51,000,000 through 51,000,002. These ranges are disjoint from the earlier allocations and from each other. The 128 panels and four arms are fixed, with no replacement for collapse.

## Off-sample measurements

One panel supplied 32,768 world continuations and 16,384 comparisons between post-contact permissions. The audit encountered absent contact, contact at zero, contact at 47, fatal settlement at contact and expenditure of the final token at contact. The archive verifier reproduced the 30 protected estimates and bounds using integer panel contrasts. For bootstrap timing the one off-sample panel occupied all 128 resampling positions. Its interval estimates have no scientific interpretation.

| Operation | Seconds | Maximum resident bytes |
|---|---:|---:|
| Collection | 9.03 | 2,719,744 |
| Compression and digest checks | 2.90 | 2,654,208 |
| Combined audit and inference | 2.47 | 168,312,832 |

The panel contained 46,402,323 raw bytes and 6,291,796 compressed bytes. Projected totals were 5.53 GiB raw and 0.75 GiB packed. The external drive had 140 GiB free before collection. Ideal six-worker projections were 193 seconds for collection and 62 seconds for packing, before contention. The serial audit measured 0.894 seconds per benchmark panel, projecting about 114 seconds. Inference took 1.577 seconds on identical contributions. Distinct panels also require sorting heterogeneous draws and resampling secondary measures. Performance projections do not affect the allocation.

## Prospective run

Collection used the sealed 128-panel allocation. The six streams per panel contained **6,140,200,424 raw bytes** and **802,669,449 compressed bytes**, excluding manifests. The [768 digest pairs](results/manifest.csv) identify those streams. The raw and packed records remain on external storage. The [frozen table digests](results/provenance.txt) identify the restored inputs.

| Operation | Elapsed seconds | Maximum resident bytes |
|---|---:|---:|
| Collection with trajectory checks | 318.54 | 10,223,616 |
| Compression and digest checks | 293.02 | 5,898,240 |
| Archive audit and inference | 191.02 | 233,078,784 |
| Separate verification of protected comparisons | 0.45 | 16,465,920 |

Within the analysis command, archive verification took 179.774 seconds and inference took 11.166 seconds. The prospective run contained 4,194,304 world continuations. No benchmark assignments entered the results. [Reproduction and verification coverage](NOTES.md) · [Scientific report](README.md)
