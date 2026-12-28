# Stage 17 verification record

The owner approved the design in writing. Commit 6f61fb9 recorded that approval before implementation. The collection engine was built from d4fdf5e. One full run completed all 128 panels. No root was replaced, no horizon changed and no additional training was selected.

## Before collection

The off-sample release suite passed 44 library and 13 desktop tests, with three existing expensive desktop replays ignored. A Rust name collision with an existing test trait was resolved by aliasing the new recorder before the run. Formatting and Clippy passed. The checks covered the fixed 144 rows and 288 action entries, unchanged ring size, seed separation, assignment balance, marker reversal, proposal changes, expiry, warm-up, missing actions, acquisition exclusion, zero-table behavior, outcome isolation, fatal attempts and the Stage 16 and greedy bridges. Fixture pairs exercised the crossover, omitted observations, factual replay and reciprocal sham timing.

## During collection and archival

- The engine verified identical paired prefixes, including death histories. H/H and A/A continuations reproduced the factual choices, observations, reserves, tokens and final learner states. Matched removals from identical cells reproduced each other.
- The six fee interventions checked energy conservation, factual replay, fee-free identity and truncation. Only complete donors generated the set of controlled comparisons.
- All 1,536 temporary CSVs were checked against 192 compressed shards by hashing the concatenated contents with one header per shard. A second successful comparison preceded removal of temporary duplicates.
- The independent Python trace replay checked 32,265,787 attempts in 24,800 histories on 256 roots. It reconstructed proposals, energy, commands used in feedback, pulse, evidence updates, timing rows, selected actions and recorded continuations. Its input is the recorded world, not a regenerated random stream.

## Analysis corrections and final checks

The initial Python analysis tried to verify both orders of the energy decomposition before constructing the second branch's fee contrast. It stopped with a missing key. Both contrasts are now computed first. No simulation or assignment changed. Two full analyses then produced byte-identical panel contributions, intervals, survival curves and dashboard rows.

A draft report rounded a pooled survivor count before multiplying it by two. That could change collapse totals by one. The final report sums debit and settlement deaths directly and checks all totals against the end-of-bout survival curves. A separate read of the raw life files verified 32,768 unique roots and 262,144 distinct root–context assignments per arm, totaling 2,097,152 held-out lives and 1,151,168 collapses. The corrected Markdown reproduced byte for byte.

The independent primary calculation reconstructed +0.618743896484375 points with endpoints +0.3509521484375 and +0.8957099914550779 from raw choices and visits. All 131,072 matched prefixes contributed. Agreement with the main analysis passed at absolute tolerance 1e−12.

The final release suite passed 44 library and 14 desktop tests with the same three older replays ignored. Formatting, Clippy with warnings denied and the desktop release build passed. The bundled executable matched the release binary. Dashboard values and curve monotonicity were tested programmatically. No visual inspection of the running app was performed. All 62 Stage 16 checksum entries remained intact.

[Protocol](DESIGN.md) · [Report](README.md) · [Archive guide and reproduction](NOTES.md#reproduction)
