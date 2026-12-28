# Stage 12 · Interpretation and verification

[Approved design](DESIGN.md) · [Complete tables](README.md)

## What the learner used

After true reversal, the active learner selected the new marker in 99.99% of free-choice cases. Replay reached 99.92% and the blind observer 99.99%. At that same marker, with both commands equally represented, active balanced accuracy was 77.98%, compared with 58.09% for shuffled history and approximately 50% for replay and blind. The paired historical advantage was +19.89 pp [19.71, 20.06]. The advantage held in A→B and B→A. Their difference was +0.24 pp [−0.10, +0.60], inside the approved ±5 pp band.

With the pulse held fixed, active decisions differed across opposite commands in 74.69% of matched pairs. Both decisions were correct in 65.32% [65.07, 65.58]. With the command fixed, both opposite-bait decisions were correct in 65.89% [65.65, 66.13]. These rates and both command-specific accuracies passed the approved bounds. The learner used the command together with the pulse to decide at tick 6 before terminal feedback at tick 8.

The command-labelled passive observer reproduced every count and matched decision, including the inverted reads. A complete labelled history suffices to reconstruct this learner. The results support a role for correct historical correspondence and access to the command label during interpretation. They leave personal authorship of the action unestablished. The matched assay imposed the command. The inversion changed only the label used for lookup after the physical probe.

## Limits and failed checks

**The full live-contingency criterion failed.** The historical advantage at the old marker in sham was +4.29 pp [4.19, 4.38], entirely below the required +5 pp. Both shadow-site comparisons passed equivalence. The primary reversal result stands under the registered rules.

**Uneven experience matters.** On reversal at new, accuracy was 87.44% on the more sampled command and 68.51% on the less sampled command. Free-choice accuracy was 87.45%. Although the fixed command identities had similar population means, individual histories often concentrated on one command. At new after reversal, 2,256 roots had never issued one command and 6,765 lacked at least one command–pulse cell. At old in sham those counts reached 18,057 and 28,680. All roots stayed in the analysis. Empty cells yield leave under the original rule.

The permutation preserved command frequencies by marker and phase. Only 0.46% of recorded labels changed at new after reversal and 0.05% at old in sham, weighted by visits. Repeated labels often exchange places without changing value. The shuffled observer retained above-chance performance. Treat this as a test of the specified frequency-preserving permutation. The data cannot establish how much of the sham result is due to sparse command coverage.

**The inverted read is a dependent check.** For every controlled-site trial, a paired trial with opposite command and opposite bait has the same pulse under shared noise. Inverting a command label therefore assigns the other trial's decision to the opposite correct outcome. Over all pairs, inverted accuracy equals 100% minus aligned accuracy for every command-indexed table. The interaction is twice the primary effect, with rounding applied independently. This algebraic dependence was identified during analysis and verified for every controlled-site snapshot. The inversion and interaction estimates are reported as approved, with no independent replication implied. The blind arm's exact 50% is likewise a calibration property. The replay result is empirical and rounded.

## Verification and archives

Written approval was registered in `2e33f58` before implementation in `f9da409`. Off-sample fixtures compared the ordinary Stage 11 random donor’s full trajectory and all three original free assays with Stage 12. Further checks covered marker symmetry, empty cells, matched response pairs, immutable evaluation, and separation of replay and donor updates. Every online step checked the labelled copy's counts. Every matched test checked its decisions. Free-choice summaries were also checked for equality. M4 remains a [historical reference](../07-active-probing/README.md).

- [Root summaries](scores.csv.gz) contain 983,040 rows. Each root has one acquisition checkpoint and seven per continuation, each scored at old and new. Branch codes 0, 1 and 2 denote acquisition, reversal and sham. Marker codes 0 and 1 denote A and B. Changed counts are cumulative across acquisition and the independently shuffled available continuation prefix. Each history records counts by command, pulse and outcome. The blind table pools commands in bin zero. Free fields summarize 32 free cases and repeat across the two marker rows. Matched stay and leave counts each have denominator 16 per command. Pair counts have denominator 32. Same-pulse pair fields on shadow sites are unused zeros.
- [Online records](online.csv.gz) include the single acquisition and both continuations for the 32 lowest roots in each direction. World draws for both sites are audit fields. [Matched records](matched.csv.gz) give the physical probe, pulse, and nine aligned or inverted decisions on the same sample. Each snapshot has 128 probes. Layout is the scene index modulo four, and its next bit selects the old marker's side.
- [Analysis](../../research/src/early.rs) verifies all counts, marginals, assignment cells and score invariants, then reconstructs sampled histories and decisions from 557,056 online and 122,880 matched records. Bootstrap inference uses all approved roots within their strata. The nominal interval checks are pointwise. Rates and differences use full precision before rounding.

## Reproduction

Use the [Rust archive tools](../../research/README.md) from the repository root. The following checks use the recorded Stage 12 data. Choose a new output directory for each analysis.

```sh
cargo build --release --locked --manifest-path research/Cargo.toml --target-dir target
D=experiments/12-command-and-pulse
target/release/research 12 trace
target/release/research 12 analyze "$D" target/check12
```

To repeat the approved simulation, keep the archive intact and use new directories. The Rust tools refuse to overwrite output directories.

```sh
cargo build --release --locked --bin embodied-mind-rust
target/release/research 12 collect target/repacked12
target/release/research 12 trace target/repacked12
target/release/research 12 analyze target/repacked12 target/reanalysis12
```

Add `--trace-seed 100000` to the engine acquisition or diagnostics command for a single root.
