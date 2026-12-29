# Pre-collection validation and budget

The off-sample panel used roots 30,000,000 through 30,000,255. It supplied 32,768 assigned world continuations. Original table hashes and raw/packed identities passed for all 128 panels. All six benchmark streams passed verified compression. The independent assignment, offer, assay, cost, survival, paired score and sampled physical trace checks passed before prospective collection.

| Operation | One-panel wall time | Peak resident bytes |
|---|---:|---:|
| Collection | 9.11 s | 3,194,880 |
| Pack and verify | 1.86 s | 2,523,136 |
| Audit and bootstrap together | 2.02 s | 114,737,152 |

The archive audit measured 0.521 s and the 100,000-draw bootstrap measured 1.273 s. The timing run filled the 128 panel positions with identical benchmark contributions. Its intervals have no scientific interpretation. Sorting heterogeneous estimates may take longer.

The panel generated 51,702,945 raw bytes and 11,542,884 packed bytes (22.33%). A linear projection gives 6.16 GiB raw and 1.38 GiB compressed. Six-worker ideal scaling projects 194 s for collection and 40 s for packing, before drive contention. Serial auditing projects 67 s plus bootstrap and reporting. The external volume had 158 GiB free before collection. All 50 engine tests and six archive-tool unit tests passed. The optional all-stages historical archive integration test is outside this run. The Stage 20 archive audit is a separate required command.

## Observed prospective run

Collection took 349.37 s (10,289,152 peak resident bytes). Packing and verifying the six primary streams took 515.53 s. Their total sizes were 6,849,886,313 raw bytes and 1,491,703,410 compressed bytes. The archive audit took 116.431 s, followed by 2.937 s for the bootstrap. The combined analysis peaked at 216,465,408 resident bytes.

The additional exact-visit replay used the same assignments and took 366.19 s. Its 128 shards totaled 235,593,712 raw bytes and 31,989,189 compressed bytes. Packing and verifying them took 80.41 s. Secondary encounter reporting took 77.19 s. Several operations shared the external drive concurrently. The elapsed times overlap, and ideal six-worker throughput overestimated packing speed. The primary and exact-visit streams together occupied 8,609,172,624 bytes including raw and compressed versions, before filesystem overhead and analysis products.
