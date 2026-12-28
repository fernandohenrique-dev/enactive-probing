# Stage 11 · Interpretation and verification

[Results](README.md) · [Approved protocol](DESIGN.md) · [Stage 10 comparison](../10-self-directed-reversal/README.md)

## What changed

The ordinary Stage 10 learner retained the old preference after reversal in 88.54% of fresh blocks. Persistence fell to 0.03% under surprise timing and 0.02% under random timing. All intervention blocks visited the new marker. With exploration disabled at assessment, new-site choice reached 99.96% and 99.98%, respectively. The stricter switch endpoint also requires an initial old preference. The 3,513 roots without that preference remained in the denominator, placing the attainable switch rate at 89.28%.

The primary surprise-versus-baseline contrast was +88.50 pp [88.15, 88.85]. Its A→B minus B→A difference was +0.69 pp [−0.02, +1.39]. Both directions cleared zero. The direct gain in true reversal and reduction in persistence both cleared +5 points. The corresponding random intervention also passed. Restoring pre-boundary new-site counts in the final frozen assay reduced new-site choice by 96.84 points for surprise and 97.04 for random. This supports a contribution from evidence acquired at the alternative, conditional on the observed old-site history.

## Timing and interpretation

The surprise schedule redirected a mean of 45.302 probes following alarms and 18.698 at deadlines in true reversal. Sham also generated frequent alarms (44.536 per root). The signal measures predictive error and has limited specificity for a reversal. The median first new-site visit after reversal occurred at bout 6 under surprise timing and bout 28 under random timing. These latencies are descriptive. The final reversal-specific switch difference was −0.02 pp [−0.05, +0.01], inside the approved ±5 pp equivalence band. Timing superiority failed. The near-ceiling final preferences limit sensitivity to differences in adaptation speed. The experiment tests two complete schedules at one budget, with the intervention enabled at the experimental boundary.

Exact replay and action-blind observers reproduced almost every active switch. For surprise timing, their switch effects were both about +89.26 pp. Both passive calibration requirements failed. The matched records were sufficient to reproduce the site preference, so the switch cannot be attributed specifically to control over the probe command. Passive learners received the donor's sample path. Their independent ability to generate that path remains untested.

After reversal, balanced stay-or-leave accuracy reached 87.49% for surprise and 87.50% for random, versus 54.24% for baseline. Passive controls remained near chance. This secondary pattern supports a distinction between selecting a site and using the response to one's own command. [M4](../07-active-probing/README.md) remains historical.

## Verification and files

Approval was registered in `f78faf0` before the instrument in `8ef3091`. The original three Stage 10 exports reproduced byte for byte. Off-sample fixtures checked retention, alignment with the Stage 10 trajectory, threshold timing, window budgets and common commands. The full archive contains 196,608 continuations. All 131,072 intervention continuations had exactly one redirect in each 64-bout window. An eligible surprise alarm at the last offset takes priority over deadline fallback.

- `blocks.csv.gz` has one row per root, policy and continuation. Marker 0 is A and 1 is B. Zero is the missing-event code for first visits and redirects. Each checkpoint and arm stores counts over 32 frozen scenes and summed net energy. The final field contains pipe-separated redirects. Each entry lists bout, trigger, executed marker, command and ordinary returns to that marker before the next redirect or horizon, separated by colons.
- `trace.csv.gz` covers the 32 lowest roots per direction, with the common acquisition recorded once. A score of −1 indicates fewer than 16 previous errors. Latent site draws are audit fields only. [Trace verification](../../research/src/trace.rs) independently reconstructed the rolling errors, pre-update probabilities, alarm and fallback decisions, shared worlds, commands, outcomes and recorded redirects for 1,605,632 events.
- [Analysis](../../research/src/early.rs) checks the block records and creates the tables and [offset counts](trigger-times.csv). All inference uses roots as the independent units. Small nonzero rates may display as 0.00% after rounding. The category counts are exact.

## Reproduction

Use the [Rust archive tools](../../research/README.md) from the repository root. The following checks use the recorded Stage 11 data. Choose a new output directory for each analysis.

```sh
cargo build --release --locked --manifest-path research/Cargo.toml --target-dir target
D=experiments/11-revisiting-alternatives
target/release/research 11 trace
target/release/research 11 analyze "$D" target/check11
cmp "$D/trigger-times.csv" target/check11/trigger-times.csv
```

To repeat the approved simulation, keep the archive intact and use new directories. The Rust tools refuse to overwrite output directories.

```sh
cargo build --release --locked --bin embodied-mind-rust
target/release/research 11 collect target/repacked11
target/release/research 11 trace target/repacked11
target/release/research 11 analyze target/repacked11 target/reanalysis11
```

Use `--stage 11 --acquisition --trace-seed 60000` for one online history. The desktop selector recomputes all roots.
