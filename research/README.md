# Rust tools for reproducing Stages 10–21

The `research` executable reads the study archives, reconstructs decisions and computes paired intervals. It builds separately from the engine and does not import the simulator. Compression uses the Rust backend of `flate2`. SHA-256 checks use `sha2`. Both are pinned in the [tool lockfile](Cargo.lock).

## Start with the published data

Use a Rust 2024 toolchain and run the commands from the **repository root**. The first build may need to download locked crates.

```sh
cargo build --release --locked --manifest-path research/Cargo.toml --target-dir target
target/release/research 17 primary
```

The first number is the H minus A estimate. The next two numbers are the endpoints of its paired 95% interval. The expected result is **+0.618744 [0.350952, 0.895710]** points. The upper endpoint lies below the registered +1 point margin. This check uses archived lives and choices without training another controller.

For a full reconstruction, give the input directory and a destination that does not exist. The Stage 17 example below also verifies the published checksums, replays recorded histories and checks the reconstructed panel estimates.

```sh
D=experiments/17-preserving-alternative-experience
target/release/research 17 verify
target/release/research 17 trace
target/release/research 17 analyze "$D/data" target/check17
target/release/research 17 panels target/check17
target/release/research 17 report target/check17
```

The output includes a compact Markdown report, interval and panel tables, survival, dashboard data and a separate summary of assigned outcomes. The original [Stage 17 report](../experiments/17-preserving-alternative-experience/README.md) retains the interpretation and original layout. An incomplete output directory from a failed check is unsuitable for publication. Keep it for diagnosis and use a fresh directory on retry.

## Commands

Each command follows `target/release/research STAGE`. Brackets indicate optional arguments.

| Command | Stages | Behavior |
| --- | --- | --- |
| `verify` | 13–17 | Check every entry of the stage's published SHA-256 manifest. |
| `trace [DATA]` | 10–17 | Reconstruct the recorded sample using observed world draws, commands, feedback and applicable fork rules. |
| `primary` | 14–17 | Reconstruct the headline comparison and check it against the published result without writing files. |
| `analyze [DATA [NEW_OUTPUT]]` | 10–17 | Without a destination, print root-level comparisons or a headline check. Supply both paths for a full study reconstruction. |
| `panels [REPORT]` | 15–17 | Recompute intervals from the panel contributions and check the interval table in that directory. |
| `report [REPORT]` | 15–17 | Print Markdown from interval tables. Stage 17 includes ordered decision rules and support checks. |
| `breakdown REPORT NEW_CSV` | 16 | Reconstruct the descriptive breakdown from decisions and effects. |
| `collect NEW_DATA` | 10–13 | Run the Rust engine and compress its output. Stage 13 also separates policies and writes the slot ledger. |
| `pack RAW NEW_DATA [LOG]` | 14–17 | Combine complete panel files, verify identical headers and hash each decompressed shard against the concatenated inputs. The optional live log lets the packer wait for completed panels. |

The default data directory is the experiment folder for Stages 10–13 and its `data/` subdirectory for Stages 14–17. The panel and report commands default to the experiment folder. The analysis is designed for the fixed, approved assignments. Keep the published archive present because the code checks the rebuilt results against its schema and reference values.

For a fresh collection, build the engine with `cargo build --locked --release --bin embodied-mind-rust` in the same target directory. Follow the [study-specific instructions](../README.md#research-record) and reserve space for raw and compressed files. Keep large build and output directories on external storage when local space is limited. Local drive paths do not belong in the repository.

## What the checks establish

- [Early studies](src/early.rs) resample 32,768 paired roots within four physical marker and polarity strata. The Stage 13 minority command follows the reference policy's history in the corresponding branch.
- [Finite-life studies](src/late.rs) keep the complete assigned denominator and count the fatal attempt. [Training checks](src/training.rs) reconcile the practice allocation and update totals. [Trace replay](src/trace.rs) checks recorded events independently of the simulator.
- [Reserve and attribution](src/decisions.rs) reconstruct matched decisions, ledger windows and intervention comparisons. [Detailed exports](src/decisions/details.rs) preserve missing contrasts when the required copies collapse.
- [Stage 17](src/maintenance.rs) reconstructs each numerator and denominator, including the crossover, omission and energy interventions. The [report](src/report.rs) uses unrounded interval limits.
- [Resampling](src/stats.rs) uses the recorded PCG64 seeds and 10,000 paired draws with linear percentiles. In Stages 14–17 the unit is the whole training panel. Ratio estimates resample numerator and denominator together.

For the Stage 18 collection, matched replay, panel analysis and archive commands, see [Stage 18 reproduction](../experiments/18-policy-handoff/NOTES.md).

Stage 19 uses the [retrospective archive protocol](../experiments/19-responsiveness-and-discrimination/NOTES.md). Stage 20 uses [frozen inputs and fresh roots](../experiments/20-temporal-organization/NOTES.md), with 100,000 paired draws across 128 panels. The public panel table also permits a statistics-only reproduction.

Stage 21 compares redirect permissions before and after the first completed alternative feedback. The [verification commands](../experiments/21-first-contact-and-continued-exploration/NOTES.md) use the published integer panels for the 30 protected comparisons. The complete run also reconstructs the contact, permission and cost ledgers for all 48 positions per assigned life.

## Tests

```sh
cargo fmt --check --manifest-path research/Cargo.toml
cargo clippy --release --locked --manifest-path research/Cargo.toml --target-dir target --all-targets -- -D warnings
cargo test --release --locked --manifest-path research/Cargo.toml --target-dir target
cargo test --release --locked --manifest-path research/Cargo.toml --target-dir target --test archives -- --ignored --nocapture
```

The final command is the longer [archive regression](tests/archives.rs). It runs all eight stages against the existing data, including the sampled traces. It checks the early tables at published precision, verifies the 52 displayed Stage 14 intervals and recomputes 72, 213 and 2,787 intervals for Stages 15, 16 and 17. It compares the survival curves, dashboards, trigger offsets and Stage 16 breakdown byte for byte. For detailed decision exports, fields must match exactly or agree numerically within 1e−9. Markdown layouts, floating-point spellings and gzip container bytes can differ.

The pre-migration source and manifests remain available in Git at `95fb906`. The published measurements and original stage reports remain in place.
