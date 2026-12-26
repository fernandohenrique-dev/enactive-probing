# Enactive Probing

Enactive Probing is a Rust research project inspired by the enactive approach of Francisco Varela, Evan Thompson, and Eleanor Rosch. It studies how agents regulate contact with uncertain bait, then asks whether their own exploratory actions help them learn what to do before feedback arrives.

In Stage 7, active learning reached **87.45%** balanced pre-outcome stay-or-leave accuracy at new positions, compared with **51.52%** for yoked replay. Both learners usually chose the informative site. The stronger result concerns how the agent used the response to its probe. [Stage 7 methods and results](experiments/07-active-probing/README.md)

## Run the reference experiments

The engine and CLI use the Rust standard library. The desktop app uses egui through eframe.

```sh
cargo run --locked --release -- --stage 6 > pairs.csv
cargo run --locked --release -- --stage 9 | gzip -n > assessments.csv.gz
cargo run --locked --release -- --stage 9 --acquisition | gzip -n > acquisition.csv.gz
cargo run --locked --release -- --stage 8 > trials.csv
cargo run --locked --release -- --stage 8 --acquisition > acquisition.csv
cargo run --locked --release -- --stage 7 > stage7-trials.csv
cargo run --locked -- --help
cargo test --locked --features desktop
```

Stage 6 writes one row per seed, timing condition, and dwell limit, using seeds 3000–3511 by default. Stage 7 writes one row per transfer bout and arm, using acquisition seeds 4000–4511 and transfer seeds 5000–5511 by default. Stage 8 exports transfer and acquisition records under the approved, fixed seed ranges. Stage 9 exports the approved reversal study across five checkpoints or its acquisition audit. The CSVs under `experiments/` are the recorded runs. The commands above write fresh copies to the project root.

Stage 10 uses fixed seed blocks and exports frozen assay summaries, online probe counts, and a trace audit. The deterministic engine and exports use Rust. The archived interval analysis uses Python with NumPy.

```sh
mkdir -p target/stage10
cargo run --locked --release -- --stage 10 | gzip -n > target/stage10/assays.csv.gz
cargo run --locked --release -- --stage 10 --diagnostics | gzip -n > target/stage10/diagnostics.csv.gz
cargo run --locked --release -- --stage 10 --acquisition | gzip -n > target/stage10/trace.csv.gz
python3 experiments/10-self-directed-reversal/analyze.py target/stage10
```

Add `--trace-seed N` to the Stage 10 acquisition export to audit one root in the approved range 20000–52767.

<details>
<summary>CLI commands for the earlier stages</summary>

```sh
cargo run --locked --release -- --stage 1 --seed 2000 --seeds 512 --ticks 120
cargo run --locked --release -- --stage 2 --seed 2000 --seeds 512 --ticks 120
cargo run --locked --release -- --stage 2 --dwell 9 --seed 2000 --seeds 512 --ticks 120
cargo run --locked --release -- --stage 4 --dwell 9 --seed 2000 --seeds 512 --ticks 120
cargo run --locked --release -- --stage 5 --timing nutrient-delay --dwell 9 --seed 2000 --seeds 512 --ticks 120
cargo run --locked --release -- --stage 5 --timing earlier-trap-damage --dwell 9 --seed 2000 --seeds 512 --ticks 120
```

Repeat the Stage 2 dwell override from 1 through 13 ticks for the Stage 3 sweep. The Stage 4 and 5 commands accept the same dwell limits.

</details>

## Desktop interface

```sh
cargo run --locked --release --features desktop --bin embodied-mind-ui
```

The native app, Embodied Mind, opens on Stage 9. Select **Stage 12 · Command and pulse** and **Run experiment** to compare free site selection and matched decision accuracy for the five histories. Select **Stage 11 · Revisiting alternatives** and **Run experiment** for retained switch rates and separate alarm, deadline and random counts. Select **Stage 10 · Self-directed reversal** and **Run experiment** to compare the frozen active, replay, and action-blind results for reversal and sham. Stage 7 shows the historical M4 reference. Earlier stages are available from the stage selector.

## Research record

| Stage | Experiment |
| --- | --- |
| Pilot | [Eight-seed smoke test](pilot-pairs.csv) |
| 1 | [Delayed bait and the Reactive baseline](experiments/01-delayed-bait/README.md) |
| 2 | [Six-tick dwell control](experiments/02-fixed-dwell/README.md) |
| 3 | [Fixed-dwell sweep](experiments/03-dwell-sweep/README.md) |
| 4 | [Joint timing shift](experiments/04-shifted-timing/README.md) |
| 5 | [Isolated timing shifts](experiments/05-isolated-timing/README.md) |
| 6 | [Four timing conditions on new seeds](experiments/06-new-seeds/README.md) |
| 7 | [Active probing with yoked replay](experiments/07-active-probing/README.md) |
| 8 | [History-relative probe choice](experiments/08-probe-choice/README.md) · [Approved design](experiments/08-probe-choice/DESIGN.md) |
| 9 | [Contingency reversal](experiments/09-contingency-reversal/README.md) · [Approved design](experiments/09-contingency-reversal/DESIGN.md) |
| 10 | [Self-directed contingency reversal](experiments/10-self-directed-reversal/README.md) · [Approved design](experiments/10-self-directed-reversal/DESIGN.md) |
| 11 | [Revisiting alternatives after reversal](experiments/11-revisiting-alternatives/README.md) · [Approved design](experiments/11-revisiting-alternatives/DESIGN.md) · [Interpretation and reproduction](experiments/11-revisiting-alternatives/NOTES.md) |
| 12 | [Using the probe command to interpret the pulse](experiments/12-command-and-pulse/README.md) · [Approved design](experiments/12-command-and-pulse/DESIGN.md) · [Interpretation and reproduction](experiments/12-command-and-pulse/NOTES.md) |
| 13 | [Balancing command experience under a fixed probe budget](experiments/13-command-coverage/DESIGN.md) · Draft awaiting written approval |

Each new stage starts with a design for review. Implementation and data collection begin after approval. The stage directory holds the approved design, verification record, raw data, paired analysis, and interpretation. Record deviations and label exploratory analyses in that directory.

## Code and data

| Path | Responsibility |
| --- | --- |
| [`src/arena.rs`](src/arena.rs) | Seeded bait layouts, timing conditions, and shared tick-by-cell noise |
| [`src/policy.rs`](src/policy.rs) | Reactive movement, timed departure, and M4 damage accumulation |
| [`src/lib.rs`](src/lib.rs) | Delayed-bait simulation and episode metrics |
| [`src/probing.rs`](src/probing.rs) | Stage 7 acquisition, yoked replay, and frozen transfer |
| [`src/main.rs`](src/main.rs) | Experiment CLI and CSV output |
| [`src/bin/desktop.rs`](src/bin/desktop.rs) | egui desktop runner |
| [`experiments/`](experiments/) | Study methods, archived runs, and analysis |

In the delayed-bait arena, controllers share one exogenous noise field within each seed. M4 disengages at 12 units of accumulated evidence and avoids the cell for 20 ticks. The fixed-dwell controls share the avoidance window. Episode fields include `ticks_alive`, which counts ticks started alive including the fatal tick, and `early_nutrient_departures`, which counts exits before the first payout. Encounters that end before a payout because of collapse or the horizon are recorded as censored.

The project is distributed under the [MIT License](LICENSE).
