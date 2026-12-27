# Enactive Probing

**Can an agent learn where to look and still miss what the signal means?** In Stage 12, a passive observer chose the informative site **99.92%** of the time. When tested at that site with both probe commands equally represented, it made the right stay-or-leave decision only **50.00%** of the time. The active learner reached **77.98%** on the same test. [Stage 12 results](experiments/12-command-and-pulse/README.md)

Enactive Probing is an independent research project built in deterministic Rust. It takes inspiration from *The Embodied Mind* by Francisco Varela, Evan Thompson and Eleanor Rosch. The experiments use a small tabular learner to study how an agent's actions shape the evidence it encounters and how it adapts when a previously useful rule changes.

**Stage 16 update** · [Can the agent distinguish a change in its environment from the consequences of exploring?](experiments/16-exploration-and-environment/NOTES.md)

**Progress** · [Stages 10–14 inspection](reviews/stages-10-14/README.md) · [16 completed stages](#research-record) · [Stage 17 proposal](experiments/17-preserving-alternative-experience/DESIGN.md) · [Run it locally](#run-it-locally)

## The task

An agent encounters two sites, A and B. It chooses one site and issues one of two probe commands. A binary pulse arrives. The agent must decide whether to stay for food or leave to avoid a trap **before the outcome arrives**.

At one site, interpreting the pulse depends on the command. For example, under one mapping, a pulse of 1 after a left probe suggests food. The same pulse after a right probe suggests a trap. Noise flips the pulse one time in eight on average. At the other site, a hidden random command replaces the agent's command in the response rule.

After the initial learning period, we can change which site responds to the agent's command. We compare two continuations from the same learned state. In **reversal**, control moves to the other site. In **sham**, control stays where it was. We freeze learning and test on new layouts so the test itself cannot teach the answer.

## What changed across experiments

- **Stage 10 · A learned preference can block discovery.** After reversal, 88.82% of learners never probed the alternative in 4,096 opportunities. [Results](experiments/10-self-directed-reversal/README.md)
- **Stage 11 · A small exploration budget broke that pattern.** Redirecting 64 of 4,096 probes raised the retained switch rate from 0.74% to 89.25% with surprise timing and 89.26% with random timing. Both schedules reached equivalent final performance within the prespecified margin. Passive observers reproduced almost all switches. [Results and limitations](experiments/11-revisiting-alternatives/NOTES.md)
- **Stage 12 · We tested what the learner did with the pulse.** We gave every learner the same site, command and pulse, then compared decisions across five versions of the learning history. [Protocol](experiments/12-command-and-pulse/DESIGN.md)

## Stage 12 results

Each row uses the same donor's observations. The first test lets the learner choose where to probe. The second tests both commands equally at the newly informative site after reversal. Balanced accuracy gives equal weight to staying with food and leaving a trap.

| Learning history | Chose informative site | Matched decision accuracy |
| --- | ---: | ---: |
| Active learner with its executed commands | 99.99% | **77.98%** |
| Observer with command labels shuffled within site and phase | 98.79% | 58.09% |
| Replay with independent command labels | 99.92% | 50.00% |
| Observer with command labels removed | 99.99% | 50.00% |
| Passive copy given the executed commands | 99.99% | **77.98%** |

Across **32,768 independent seeds**, correct historical pairing improved accuracy over shuffled labels by **19.89 percentage points** (paired 95% bootstrap interval 19.71 to 20.06). The passive copy reproduced every active count and decision. For this learner, a complete labelled record was sufficient to reconstruct the behavior. Whether an observer could independently generate that useful history remains open. [Full tables and controls](experiments/12-command-and-pulse/README.md)

**Two limits matter.** Shuffled reversal accuracy was 58.09%, outside the prespecified 45–55% chance band. In sham, the advantage over shuffled labels was **4.29 points** (95% interval 4.19 to 4.38), below the +5 target. At the original informative site, 18,057 learners had used only one command. That left few distinct labels for the shuffle to exchange. [Interpretation and audit](experiments/12-command-and-pulse/NOTES.md)

## Stage 13 · Where to spend 64 probes

In Stage 12 after reversal, learners reached **87.44%** accuracy with their more frequently practiced command and **68.51%** with the less practiced one. We tested three schedules on another 32,768 roots. Each schedule used 64 of the same 4,096 probes per continuation.

1. Revisit the other site and choose a random command.
2. Divide scheduled probes equally between sites and choose a random command.
3. Use the same site schedule as in 2 and choose the less practiced command at each site.

**Most of the gain came from scheduling both sites.** After reversal, accuracy on the command least practiced under schedule 1 rose from **68.58%** to **84.87%** under schedule 2 and **86.47%** under schedule 3. Targeting the less used command added **1.60 percentage points** over schedule 2 (paired 95% interval 1.51 to 1.69). That missed the prespecified +5 point target.

Both site-balanced schedules resolved the Stage 12 sham shortfall. The active learner improved and shuffling became more disruptive. There was a trade-off during reversal. Both schedules earned less energy during learning despite identical probe costs. [Interpretation and verification](experiments/13-command-coverage/NOTES.md) · [Full tables](experiments/13-command-coverage/README.md) · [Approved protocol](experiments/13-command-coverage/DESIGN.md)

## Stage 14 · When is another probe worth the cost?

We gave the learner a finite reserve. It could redirect up to 64 probes or use none. A small tabular controller learned from survival across practice episodes. On unseen lives we froze its timing rule while the agent continued learning how to interpret pulses.

**The learner beat an exchanged schedule but failed the full timing test.** Across 32,768 held-out roots in eight contexts, it lived 330.5 bouts longer than a control that copied another agent’s redirect times. It lived 121.0 fewer bouts than the ordinary greedy agent. At the standardized decision on bout 33, the learned rule selected slightly worse moments than random allocation at the same expected rate. In 87.64% of reversal roots, the agent had yet to observe any post-switch feedback. All 149,883 collapses in the learned arm counted.

The difference depended on whether the world changed. In exploratory comparisons over the entire challenge, learned timing gained 3.42 lifetime points over greedy in the reversal branch and lost 9.32 points when control stayed at the original site. [Report and limitations](experiments/14-exploration-and-viability/NOTES.md) · [Paired intervals](experiments/14-exploration-and-viability/README.md)

## Stage 15 · Same reserve, different histories

We kept the 144-state budget and replaced one input with the change in reserve over the preceding 12 bouts. At the same current reserve, would the learner explore differently after deterioration, stability or recovery?

**The correct history did not establish a timing advantage.** Exchanging the history code within matched groups gave a reference with the same expected number of redirects. The original code's advantage was −0.0033 percentage points of the next 256 bouts (paired 95% interval −0.0100 to +0.0032). All 524,288 scheduled decisions counted, including 142,034 after collapse and 209,276 with no tokens left.

In exploratory comparisons, changing only the history input from deterioration to recovery changed the action in **54.24%** of supported decisions. Yet the trajectory policy averaged 1,726 bouts alive, compared with 1,832 for the original Stage 14 rule and 1,980 for greedy on the same new roots. Against greedy it gained 1.30 lifetime points after reversal and lost 13.71 in sham. [Interpretation and limits](experiments/15-reserve-trajectory/NOTES.md) · [Full results](experiments/15-reserve-trajectory/README.md)

## Stage 16 · When did exploration contribute to the decline?

We kept 144 timing states and compared the returns of exploratory and ordinary probes during a decline. A control shuffled their correspondence while preserving settlements and charges at each lookup. Across 32,768 new roots in eight contexts, the correctly paired learner averaged 1,932 bouts alive and the shuffled learner averaged 1,959. **The difference was −0.654 lifetime points** (paired 95% interval −1.623 to +0.321). The approved target required the entire interval above +2. All collapses counted.

The evaluator separately changed the mapping, waived fees and suppressed redirects. It found 63,576 prefixes where deterioration tracked the mapping under both schedules. The learner had used only ordinary probes in 58,247 of those windows, leaving it without a recent alternative to compare. The complementary schedule-dependent pattern occurred in 1,298 prefixes, 13 short of the minimum. The study leaves the learner's ability to distinguish these sources unresolved. [Interpretation and limits](experiments/16-exploration-and-environment/NOTES.md) · [Complete results](experiments/16-exploration-and-environment/README.md)

### A question for the ARC-AGI community

These experiments measure adaptation in a two-site environment. Their percentages refer to decisions in this task. The connection to ARC-AGI is a research question about generalization from limited experience.

**What transfer test would distinguish an agent that learned a reusable action–response rule from one that memorized the command–pulse combinations it encountered?** The current learner stores counts for each combination, making it a concrete baseline for that discussion.

## Run it locally

With a Rust toolchain supporting the 2024 edition, run these commands from the repository root. The engine and CLI use the Rust standard library. The optional desktop interface uses egui through eframe.

### Inspect one seed

```sh
cargo run --locked --release -- --stage 12 --diagnostics --trace-seed 100000 | head -n 5
```

Compare `command`, `pulse`, `stay_active` and `stay_blind`. A stay value of 1 means the learner stayed. Use `--acquisition` in place of `--diagnostics` to inspect the online history that produced those decisions.

### Explore in the desktop app

```sh
cargo run --locked --release --features desktop --bin embodied-mind-ui
```

The app opens on Stage 9. Select **Stage 16 · Exploration and environment** and **View archived study** to compare survival curves by condition and see the primary paired interval. Stages 14 and 15 also use archived studies. Select **Stage 13 · Command coverage** and **Run experiment** to recompute reversal and sham totals. Expand the scheduled changes to see which choices actually changed. Stage 12 compares command histories. Stage 11 displays alarm, deadline and random probe counts. Stage 10 shows the reversal and sham trajectories.

### Recreate the latest report

With Python 3, NumPy and pandas installed, verify the Stage 16 archive and regenerate its tables.

```sh
D=experiments/16-exploration-and-environment
(cd "$D" && shasum -a 256 -c SHA256SUMS)
mkdir -p target/check16
python3 "$D/audit_trace.py"
python3 "$D/analyze.py" "$D/data" target/check16 > target/check16/README.md
python3 "$D/check_primary.py" "$D/data" target/check16
python3 "$D/breakdown.py" target/check16
diff -u "$D/README.md" target/check16/README.md
```

For a fresh simulation, follow the [Stage 16 reproduction instructions](experiments/16-exploration-and-environment/NOTES.md#reproduction), the [Stage 15 reproduction instructions](experiments/15-reserve-trajectory/NOTES.md#reproduction), the [Stage 14 reproduction instructions](experiments/14-exploration-and-viability/NOTES.md#reproduction), the [Stage 13 reproduction instructions](experiments/13-command-coverage/NOTES.md#reproduction) or the [Stage 12 instructions](experiments/12-command-and-pulse/NOTES.md#reproduction). The [Stage 11 notes](experiments/11-revisiting-alternatives/NOTES.md#reproduction) also include full export commands.

<details>
<summary>CLI commands and tests for Stages 1–10</summary>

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

## Research record

| Stage | Experiment |
| --- | --- |
| Pilot | [Eight-seed smoke test](pilot-pairs.csv) · [Same runs with ticks alive for both agents](pilot-pairs-with-lifetimes.csv) |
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
| 13 | [Balancing command experience under a fixed probe budget](experiments/13-command-coverage/NOTES.md) · [Tables](experiments/13-command-coverage/README.md) |
| 14 | [Can the learner tell when exploration is worth its cost?](experiments/14-exploration-and-viability/NOTES.md) · [Tables](experiments/14-exploration-and-viability/README.md) |
| 15 | [Does the path to the same reserve change when exploration pays?](experiments/15-reserve-trajectory/NOTES.md) · [Tables](experiments/15-reserve-trajectory/README.md) · [Approved design](experiments/15-reserve-trajectory/DESIGN.md) |
| 16 | [Did exploration or the environment drive the decline?](experiments/16-exploration-and-environment/NOTES.md) · [Tables](experiments/16-exploration-and-environment/README.md) · [Approved design](experiments/16-exploration-and-environment/DESIGN.md) |
| 17 | [Can the agent keep an alternative available for comparison?](experiments/17-preserving-alternative-experience/DESIGN.md) · Draft awaiting written approval |

Each new stage starts with a design for review. Implementation and data collection begin after approval. The reports link to archived runs, verification records and analyses. Each design defines the scope of its claims and the criteria for interpreting results.

## Code and data

| Path | Responsibility |
| --- | --- |
| [`src/arena.rs`](src/arena.rs) | Seeded bait layouts, timing conditions, and shared tick-by-cell noise |
| [`src/policy.rs`](src/policy.rs) | Reactive movement, timed departure, and M4 damage accumulation |
| [`src/lib.rs`](src/lib.rs) | Delayed-bait simulation and episode metrics |
| [`src/probing.rs`](src/probing.rs) | Stage 7 acquisition, yoked replay, and frozen transfer |
| [`src/probing/discovery/revisit/pulse.rs`](src/probing/discovery/revisit/pulse.rs) | Stage 12 matched probes, command shuffling and passive-copy checks |
| [`viability.rs`](src/probing/discovery/revisit/pulse/viability.rs) | Stage 14 timing policies, finite reserves, reciprocal schedules and diagnostic futures |
| [`trajectory.rs`](src/probing/discovery/revisit/pulse/viability/trajectory.rs) | Stage 15 history inputs, energy ledgers and equal-reserve decisions |
| [`attribution.rs`](src/probing/discovery/revisit/pulse/viability/trajectory/attribution.rs) | Stage 16 comparative returns and controlled schedule, fee and mapping interventions |
| [`src/main.rs`](src/main.rs) | Experiment CLI and CSV output |
| [`src/bin/desktop.rs`](src/bin/desktop.rs) | egui desktop runner |
| [`experiments/`](experiments/) | Study methods, archived runs, and analysis |

In the delayed-bait arena, controllers share one exogenous noise field within each seed. M4 disengages at 12 units of accumulated evidence and avoids the cell for 20 ticks. The fixed-dwell controls share the avoidance window. Episode fields include `ticks_alive`, which counts ticks started alive including the fatal tick, and `early_nutrient_departures`, which counts exits before the first payout. Encounters that end before a payout because of collapse or the horizon are recorded as censored.

The project is distributed under the [MIT License](LICENSE).
