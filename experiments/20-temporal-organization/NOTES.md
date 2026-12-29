# Reproduce Stage 20 from the published inputs

The [allocation seal](ALLOCATION.md) identifies the fresh roots and original panels. The [frozen input](frozen-input/members.csv) indexes the 128 original Stage 18 gzip table files in one concatenated gzip stream. Each member retains its original bytes, including the unused replica rows. Only epoch-256 original A and H policies govern Stage 20. The restore command checks the historical compressed digests, row completeness, finite values and raw data before evaluation.

From the repository root, set `STUDY` to a fresh directory on the mounted external drive and `CARGO_TARGET_DIR` to a build directory on that drive. Set `TMPDIR` to an existing external scratch directory. Supply empty destination **names** for the following commands. The programs create the directories themselves.

```sh
mkdir -p "$STUDY"
cargo build --release --locked
cargo build --release --locked --manifest-path research/Cargo.toml
ENGINE="$CARGO_TARGET_DIR/release/embodied-mind-rust"
RESEARCH="$CARGO_TARGET_DIR/release/research"
STAGE=experiments/20-temporal-organization
"$RESEARCH" 20 restore-tables "$STAGE/frozen-input" experiments/18-policy-handoff/data-SHA256SUMS "$STUDY/inputs"
cargo test --release --locked
cargo test --release --locked --manifest-path research/Cargo.toml
"$ENGINE" --stage 20 --benchmark "$STUDY/inputs/raw" "$STUDY/bench-raw"
"$RESEARCH" 20 pack "$STUDY/bench-raw" "$STUDY/bench-data" 1
"$RESEARCH" 20 analyze "$STUDY/bench-data" "$STUDY/bench-analysis" bench
"$ENGINE" --stage 20 --collect "$STUDY/inputs/raw" "$STUDY/raw"
"$RESEARCH" 20 pack "$STUDY/raw" "$STUDY/data" 128
"$RESEARCH" 20 analyze "$STUDY/data" "$STUDY/analysis" full
"$RESEARCH" 20 mechanisms "$STUDY/data" "$STUDY/mechanisms"
```

## Archive dictionary

The panel number is in each shard name. Within a panel the zero-based life id orders root, resource, history, incoming controller, schedule and world, with world changing fastest. Resource is twice the high-reserve flag plus the high-price flag. History and controller use 0 for cumulative A and 1 for recent H. Schedules 0–3 mean E, I, J and unrestricted. World 0 is reversal and world 1 is sham. Each root supplies both physical worlds in every cell. The endpoint percentages keep assigned lives in the denominator.

| Stream | Interpretation |
|---|---|
| life | Starting bank and budget, prefix and lifetime attempts, terminal bank, actual clipped debits, realized settlement, completed observations, blocked requests and separate window accounts. Death 0 = alive through horizon, 1 = fatal debit, 2 = fatal settlement. Shortfall is the part of the last posted charge the remaining bank could not pay. |
| visits | Absolute bouts of first and last completed feedback at the fixed physical new marker after the boundary (zero means absent), full and window ordinary/redirect counts, intervisit gap count/sum/min/max, ordinary new visits at denied slots, and live empty-budget attempts. Zero gaps with zero or one visit have different support. |
| assays | Read-only count among 32 scenes before the action at b, +12, +36, +48, +256 and after the final bout. A dead agent scores −1, a tie scores 16. The bank, tokens and cumulative physical new encounters accompany each assay. |
| outcomes | Engine switch and survival indicators at +48, lifetime and signed paired score. Both world rows carry the same paired score. |
| offers | Dead before slot (0), live with empty budget (1), available and declined (2), available and accepted (3). Observation −1 = no attempt, 0 = fatal debit, 1 = feedback then fatal settlement, 2 = feedback and continued life. Proposed and executed physical markers and commands are separate. |
| trace | Acquisition plus both prefixes and every full continuation for the lowest root in each physical direction per panel. The acquisition tag is A, the two prefix tags identify their builder, and continuation tags code history-controller-schedule. The world is in the context. |

The offer ranks count completed challenge observations up to the lookup. Rank zero for a last observation means none in the challenge. The acquired evidence remains in cumulative visit counts. For a positive event rank, age is current rank minus event rank plus one. Age ≤11 enters H's physical window and age ≤12 lies in the return ledger. A ledger entry can be present while the comparison lacks support. Return reasons use 0 warm-up, 1 insufficient reserve decline, 2 single-action window, 3 equal adjusted returns, 4 lower redirect returns, 5 higher redirect returns. On a dead offer the diagnostic values are unavailable. Unrestricted lookup records cover the union of nine offsets. The derived template-specific tables calculate each prior offered event separately. Offset slices of the unrestricted arm overlap across templates.

## Validation and inference

The separate research binary reads the archived assay, visit and life streams and independently checks the engine's endpoint flags, paired signed score, death and attempted lifetime. It reconciles charges with token use, reserve and the terminal debit shortfall. The physical trace check reconstructs costs through the observed reserve, attempted bouts, first feedback and ordinary/redirect visit counts for the two sampled roots in each panel. Bench fixtures also compare unrestricted assay and terminal records against the Stage 18 continuation and check identical trajectories when trace collection is toggled. Full physical-event verification is sampled. Endpoint and accounting checks cover all assignments.

[Panel contributions](results/panel-contributions.csv) contain integer numerators. Pair counts are denominators within panel, group and schedule. Incoming-H minus incoming-A compares the two timing controllers' schedule effects with builder balanced. Absolute lifetime estimates are percentages of the 4,096-bout horizon. Q is the fraction of observed switches in reversal at balanced world prevalence. Undefined conditional estimates and draws are explicit. Only the 16 pooled decision-rule intervals have multiplicity-adjusted limits. Other intervals are pointwise. The bootstrap seed is 202016 and the digest covers one byte per selected panel in draw-major order.

[Encounter rates](results/encounter-rates.csv) report actual numerator, denominator, ratio and pointwise bounds. An unrestricted planned opportunity exists on all 48 decisions. The three restricted arms have five planned opportunities each. Conditional first-feedback latency includes only lives with observed new-marker feedback by +48. A missing feedback after collapse contributes zero to assigned switch credit and no latency. The visit support table separates zero, one and repeated visits, including death before entry (reason 3), death after entry and administrative survival. Exposure and survival after handoff can both depend on the assigned schedule.

For a statistics-only reproduction, run `"$RESEARCH" 20 intervals "$STAGE/results/panel-contributions.csv" "$STUDY/recomputed"` and compare its `intervals.csv` and `draws.sha256` byte for byte with the published files.

### Exact visit timing

The following verification pass reads the archived life and visit rows, rebuilds the same assignments from the published frozen inputs, and retains the full sequence of observed new-marker encounters. It leaves the prospective records intact and adds no cases to any estimate.

```sh
"$ENGINE" --stage 20 --visit-replay "$STUDY/inputs/raw" "$STUDY/raw" "$STUDY/feedback-times"
"$RESEARCH" 20 pack-feedback "$STUDY/feedback-times" "$STUDY/feedback-data"
"$RESEARCH" 20 feedback-manifest "$STUDY/feedback-data" "$STUDY/feedback-manifest.csv"
"$RESEARCH" 20 manifest "$STUDY/data" "$STUDY/stream-manifest.csv"
"$RESEARCH" 20 report "$STUDY/analysis" "$STUDY/mechanisms" "$STUDY/TABLES.md"
```

Each feedback bitset starts at the boundary, with one bit per bout. The CSV stores little-endian *word order*. Within each 16-digit hexadecimal word the least significant bit is the earliest bout. Trailing zero words are omitted. An empty string means there was no new-site feedback. Subtract successive set-bit offsets to recover all intervisit gaps. Fatal settlement with observed feedback sets the corresponding bit. Verification compares first, last, gap extrema, ordinary and redirected counts, +48 contact, terminal reserve, tokens, death and lifetime for every assigned continuation.
