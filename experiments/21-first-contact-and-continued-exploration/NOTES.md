# Stage 21 · Reproduction and record definitions

[Approved design](DESIGN.md) · [Allocation and benchmark](ALLOCATION.md) · [Results](README.md)

## Verify the protected results from Git

The standalone Rust research package reads the published integer counts without linking the simulator. Set `STUDY` to a fresh directory on an external volume. Use the repository root as the working directory. The commands assume dependencies are already cached when running offline.

```sh
mkdir -p "$STUDY/tmp"
export TMPDIR="$STUDY/tmp"
export CARGO_TARGET_DIR="$STUDY/build"
D=experiments/21-first-contact-and-continued-exploration
cargo build --release --locked --manifest-path research/Cargo.toml
R="$CARGO_TARGET_DIR/release/research"
"$R" 21 verify "$D/results" "$STUDY/verified"
cmp "$D/results/protected.csv" "$STUDY/verified/protected.csv"
"$R" 21 report "$D/results" "$STUDY/TABLES.md"
cmp "$D/TABLES.md" "$STUDY/TABLES.md"
```

The primary calculation forms arm outcomes on matched panel totals. The second calculation applies a separate matrix of integer contrast coefficients to the public counts before resampling. This is algebraically equivalent to averaging the within-assignment contrasts because every panel contributes the same number of assignments to all four arms. Both calculations use the registered Rust PCG64 sampler and compare the SHA-256 digest of the draw-major panel indices (one byte per index). The verifier sorts integer contrasts, interpolates using rational percentile positions and compares both interval levels and point estimates to within 1e−10 points. It also checks the written classifications and first missed conditions using unrounded interval margins. The ratio Q is secondary and calculated from pooled switch totals in each draw.

## Full reconstruction

Use the same environment as above and new destination names. The Stage 20 input bundle supplies the historical frozen tables. No historical immediate-contact outcomes are needed.

```sh
cargo build --release --locked
E="$CARGO_TARGET_DIR/release/embodied-mind-rust"
cargo test --release --locked
cargo test --release --locked --manifest-path research/Cargo.toml
"$R" 20 restore-tables experiments/20-temporal-organization/frozen-input experiments/18-policy-handoff/data-SHA256SUMS "$STUDY/inputs" > "$STUDY/provenance.txt"
cmp "$D/results/provenance.txt" "$STUDY/provenance.txt"
"$E" --stage 21 --benchmark "$STUDY/inputs/raw" "$STUDY/bench-raw"
"$R" 21 pack "$STUDY/bench-raw" "$STUDY/bench-data" bench
"$R" 21 analyze "$STUDY/bench-data" "$STUDY/bench-analysis" bench
"$R" 21 verify "$STUDY/bench-analysis" "$STUDY/bench-verification"
"$E" --stage 21 --collect "$STUDY/inputs/raw" "$STUDY/raw"
"$R" 21 pack "$STUDY/raw" "$STUDY/data" full
"$R" 21 analyze "$STUDY/data" "$STUDY/analysis" full
"$R" 21 verify "$STUDY/analysis" "$STUDY/verification"
"$R" 21 report "$STUDY/analysis" "$STUDY/rebuilt.md"
cmp "$D/results/panels.csv" "$STUDY/analysis/panels.csv"
cmp "$D/results/intervals.csv" "$STUDY/analysis/intervals.csv"
cmp "$D/TABLES.md" "$STUDY/rebuilt.md"
```

Each collection has 128 panel shards per stream, except the separate single-panel benchmark. Compression compares every raw file digest with the decompressed output. Analysis checks the compressed digest and byte length before reading each panel. The [manifest](results/manifest.csv) publishes both digests and both sizes for every prospective shard. Full trajectories, local build products and temporary verification files reside on the external volume.

## Archive dictionary

Within a panel the zero-based life ID orders 256 roots, four resource settings, two builders, two incoming controllers, two worlds and four arms, with arm changing fastest. The resource index is twice the high-reserve indicator plus the surcharge indicator. Builder and controller 0 use cumulative A, 1 uses recent H. World 0 is reversal, 1 is sham. Arm indices 0–3 mean EE, UE, EU and UU. The first letter controls redirect permission through contact and the second controls later decisions. Offset zero is the boundary decision.

| Stream | What a record contains |
|---|---|
| life | Assignment labels, boundary state, full attempted lifetime, terminal resources, death, clipped debit components, realized settlement, completed observations, unpaid part of the final charge, switch indicator and contact snapshot. Death is 0 for horizon survival, 1 for fatal debit and 2 for fatal settlement. |
| positions | Exactly 48 three-digit hexadecimal words per assignment, in time order. Each word retains the active permission even after death. See bit definitions below. |
| visits | Two independent bitsets for completed physical alternative feedback by ordinary and redirected route, starting at b through the end of the challenge. Each hexadecimal word has 16 digits and its lowest bit marks the earliest offset. Words appear in chronological order. Trailing zero words are omitted. |
| assays | Frozen ordinary preference, reserve, tokens and cumulative alternative encounters before b, +12, +36, +48, +256 and after the final bout. The first assay is immediately before the action at b. A tie is 16 and unavailable preference is −1. |
| checks | One record for EE/EU and one for UE/UU within each world. Contains the EE life ID of the quartet, initial permission, first contact, first effective divergence, equal attempted bouts since b, zero tokens at contact and complete identity indicator. |
| trace | Acquisition, both prefixes and physical continuations for the lowest root in each physical direction of each panel. Continuation tags encode builder, incoming controller and arm. Context is resource plus four times world. |

**Contact encoding.** Absent contact is −1, and immediate feedback is 0. For absence all five trigger snapshot fields are −1. The snapshot stores post-settlement reserve and tokens, pre-debit reserve and tokens, then the event word in decimal. It includes a completed encounter on which settlement was fatal. The next decision is the first one eligible for a permission change.

**Position bits.** From bit 0 to bit 11 the fields are live attempt, permission, feasible redirect request, proposed marker, proposed command, executed marker, executed command, completed observation, pulse, positive payout, stay and fatal settlement. The execution route is the difference between proposed and executed markers. The observation bit determines whether the pulse, payout and stay fields exist. On unavailable positions only the permission bit may be set. A dead position under continued permission stays in that phase even when the first encounter itself was fatal.

**Identity coverage.** The [engine](../../src/probing/discovery/revisit/pulse/viability/trajectory/attribution/maintenance/handoff/temporal/contact.rs) advances separate copies with the same immutable draws, checking the complete learner, return history, action, observation and resources in lockstep until the first permitted physical divergence. It checks the entire life whenever that divergence never occurs. The [standalone audit](../../research/src/contact/audit.rs) reconstructs the 48 decisions, contact flags, resource ledger and switch endpoints for all assignments. It checks the saved full-life visit masks, assays and terminal outcomes for identical copies and reconciles physical events in the sampled traces. The full internal-state comparison occurs in the engine. The compressed records retain complete pulse-by-pulse traces for the sample.

## Public estimates

- [Panel contributions](results/panels.csv) give integer totals. Group AA, AH, HA or HH names the builder first. Old-marker and resource groups are also preserved. [Intervals](results/intervals.csv) contain arm levels, four simple effects, both main effects, dominance, interaction and the total contrast. Only the 30 protected rows have adjusted bounds. The first missed condition in [decisions](results/decisions.csv) follows the registered order. T means UU minus EE.
- [Secondary measures](results/secondary.csv) and [panel support](results/secondary-panels.csv) retain numerator, denominator and allocation. For arm rows, probabilities are fractions and other entries are means in their natural units. For single-letter rows, post-rule effects are percentage points with numerator 100 times the signed count difference. Equal bouts measure the number of equal attempted positions after entry. Conditional estimates use observed support. Missing draws are counted and an entirely unsupported estimate is undefined.
- Phase 0 includes the triggering encounter. Phase 1 contains the later positions. Planned counts include unavailable offers. Available offers are declines plus acceptances. Ordinary probes include blocked redirects. A contact can be followed by an ordinary repeat with no tokens. The affordability flag compares post-contact reserve with the next posted debit independently of remaining tokens or time.
- In phase totals, `redirect_old` counts executed redirects targeting the physical old site, including fatal debits. Both `redirect_alt` and `ordinary_alt` require completed alternative feedback. Subtracting `redirect_old` and `redirect_alt` from `accepted` gives fatal redirect debits toward the alternative. World 0 denotes reversal and world 1 denotes sham.
- The [count tables](results/counts.csv) retain first offsets, gaps, number of repeats, entry-to-assay survival status, all preference counts including deaths and ties, and identity coverage. Absent sparse cells have zero cases. Checkpoint indices 0–5 have the same order as the assay stream. Cumulative contact at offsets 0, 11, 35 and 47 includes that decision. Death before contact is a competing event.
- The two within-world conditional sets are all completed contacts and contacts with positive reserve, at least one token and a later decision in the window. The latter includes agents whose next attempted redirect could still be fatal. The report checks that paired post-rule differences outside eligibility contribute zero, including for longer-term survival.
