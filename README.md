# Enactive Probing

**When the world changes without warning, can an agent afford to keep checking the alternative?**

Enactive Probing is an independent research project built in deterministic Rust. It examines how small tabular learners adapt to change in seeded environments. The simulations need no language model or external service.

[Illustrated guide](docs/understanding-enactivism.md) · [Latest results](experiments/21-first-contact-and-continued-exploration/README.md) · [Research questions](docs/research-questions.md) · [21 completed stages](#research-record) · [Run it locally](#run-it-locally)

## A quick guide to enactivism

**Can you feel a circle with one fingertip?**

Close your eyes and touch the rim of an empty cup. Hold still for a moment. Now trace the edge until you reach your starting point.

![A fingertip touches one point, follows the rim through a curve and completes a circle.](docs/illustrations/perception-and-action.png)

*The edge guides your finger. Moving your finger lets you feel the shape.*

In the enactive view developed by Francisco Varela, Evan Thompson and Eleanor Rosch in *The Embodied Mind*, what an organism can perceive and what matters to it take shape through its ongoing interactions with the world.

**What does a cup have to do with a Rust simulation?** The agent can probe either of two sites for food. At one site, the signal depends on how it probes. That signal guides its next decision. Should it stay for food or leave to avoid a trap? It has to choose before the outcome arrives.

| Concept | The intuition | Findings |
| --- | --- | --- |
| **Embodied action** | What you do shapes what you can sense. | [Stage 12](experiments/12-command-and-pulse/NOTES.md) · After reversal, balanced stay-or-leave accuracy was **78%** with commands and **50%** without. A passive copy with correct commands matched the learner exactly. |
| **Structural coupling** | What you do shapes what you encounter. Those encounters shape what you do next. | [Stage 10](experiments/10-self-directed-reversal/README.md) · When the informative site switched, **88.82%** of learners never tried the alternative in 4,096 opportunities. |
| **Viability** | Probing costs energy. Running out ends the chance to learn anything else. | [Stage 16](experiments/16-exploration-and-environment/NOTES.md) · Matching actions to payoffs during a decline gave **no clear survival advantage** over shuffled pairings. |

**Why keep checking the other site?** A learner can become so good at using one site that it stops gathering evidence about the other. [Stage 17](#stage-17-results) asks whether the learner can keep a comparison available and use it when the world changes.

These experiments test specific behaviors in a simulation. The simulator defines the survival rule. Whether an agent can develop its own sense of what matters remains open.

[Meet Bittorio](docs/bittorio.md) · [Look up a term](docs/glossary.md) · [Read the Stages 10–14 review](reviews/stages-10-14/README.md)

## Stage 21 results

**When does access to the other site help most?** After the first completed encounter. Giving the agent more chances to redirect afterward improved its ability to distinguish a real change from a false alarm. Giving it more chances only until that encounter had a much smaller effect.

Each copy started from the same history. A real reversal moved the informative site. In the sham world it stayed put. Discrimination measures how much more often a copy switched its ordinary preference after a real change than in sham.

| When extra redirects were allowed | Switch after reversal | Switch in sham | Discrimination |
|---|---:|---:|---:|
| Neither phase | 1.012% | 0.056% | 0.957 points |
| Through first feedback only | 1.073% | 0.058% | 1.015 points |
| After first feedback only | 4.860% | 1.439% | 3.421 points |
| Both phases | 5.295% | 1.412% | 3.882 points |

Opening access afterward beat opening it initially by **2.406 percentage points** (adjusted interval +2.094 to +2.721). **No change passed all safeguards.** Both rules that improved discrimination also increased false alarms beyond the approved limit. Neither established that average sham lifetime stayed within the allowed loss.

All 4,194,304 assigned continuations counted, including collapses. The experiment changed permission to explore. The controller could decline, and ordinary choices could still reach either site. [Stage 21 report](experiments/21-first-contact-and-continued-exploration/README.md) · [Measurements and checks](experiments/21-first-contact-and-continued-exploration/TABLES.md)

## Stage 20 results

**Does spacing five chances to explore help an agent notice when the world changes?** Each schedule started from a copy of the same agent. It could accept or decline each offer. A switch counted only when the agent had sampled the new site and changed its ordinary preference before the next pulse. Switching in a sham world counted against discrimination.

Even spacing changed discrimination by **+0.028 percentage points** (adjusted interval −0.011 to +0.067). Moving the longer gaps from the ends to the middle changed it by **+0.033 points** (−0.012 to +0.079). Both differences fell inside the ±1-point practical band set before the run.

The unrestricted controller switched more often in both worlds. Its reversal–sham difference was **3.760 points**, compared with **0.872–0.916** across the five-offer schedules. All 4,194,304 assigned continuations counted, including collapses. [Full results and safeguards](experiments/20-temporal-organization/README.md) · [Numbers and denominators](experiments/20-temporal-organization/TABLES.md)

## Stage 17 results

**Tracking recent visits improved recognition by 0.619 points, below the target set before the experiment.** The experiment changed one input in a 144-state timing table. H checks whether the agent visited the alternative in the last 11 probes. A checks whether it has visited that site at least eight times in total.

Each history had two continuations. In **reversal**, the informative site changed without warning. In **sham**, it stayed the same. After 48 bouts, a preference test recorded which site the agent would choose before seeing the next pulse.

| Policy | Ready before a possible change | Net recognition at 48 bouts | Mean bouts alive | Collapses |
| --- | ---: | ---: | ---: | ---: |
| H · Recent visits | 23.415% | 2.311 points | 1,967.79 | 142,545 |
| A · Cumulative visits | 16.433% | 1.692 points | 1,911.75 | 146,156 |

A **ready** agent was alive, had a redirect token left and had sampled both sites using both ordinary probes and redirects across the last 12 bouts.

**Net recognition** counts pairs that switched after a real change and kept the old preference in sham, then subtracts pairs with the opposite pattern. The score is the difference per 100 assigned pairs. A switch required an initial preference for the old site, a visit to the other site and a subsequent preference for it. All other pairs, including ties and deaths before assessment, scored zero.

The paired 95% interval for H − A was **+0.351 to +0.896 points**. The approved test required the entire interval above +1. All further comparisons are exploratory, including the [policy crossover](#what-happened-when-the-policies-swapped-roles).

H lived about 56 bouts longer than A on average. A simple rule that automatically revisited a missing alternative lived longer than either learner, averaging **2,222.63 bouts**. The evidence was inconclusive on whether H preserved the capacity to explore again in both conditions.

The study evaluated eight policies on 32,768 fresh starting histories in eight conditions each. All **2,097,152 lives** counted, including **1,151,168 collapses**. [Full results](experiments/17-preserving-alternative-experience/README.md) · [Interpretation](experiments/17-preserving-alternative-experience/NOTES.md) · [Verification](experiments/17-preserving-alternative-experience/AUDIT.md)

## The task

The probing experiments use two sites, A and B. At either site the agent can issue a left or right command. The response is a single bit called a **pulse**.

At one site, interpreting the pulse depends on the command. For example, under one mapping, a pulse of 1 after a left probe suggests food. The same pulse after a right probe suggests a trap. Noise flips the pulse one time in eight on average. At the other site, a hidden random command replaces the agent's command in the response rule.

After the initial learning period, the site that responds to the agent's command can change. Two continuations start from the same learned state. In **reversal**, control moves to the other site. In **sham**, control stays where it was. Transfer tests record decisions on new layouts without updating the learner. During a live episode, the agent can still learn from each probe.

## What changed across experiments

- **Stage 10 · A learned preference can block discovery.** After reversal, 88.82% of learners never probed the alternative in 4,096 opportunities. [Results](experiments/10-self-directed-reversal/README.md)
- **Stage 11 · A small exploration budget broke that pattern.** Redirecting 64 of 4,096 probes raised the retained switch rate from 0.74% to 89.25% with surprise timing and 89.26% with random timing. Both schedules reached equivalent final performance within the prespecified margin. Passive observers reproduced almost all switches. [Results and limitations](experiments/11-revisiting-alternatives/NOTES.md)
- **Stage 12 · How did the learner use the pulse?** Each learner received the same site, command and pulse. The test compared decisions across five versions of the learning history. [Protocol](experiments/12-command-and-pulse/DESIGN.md)

## Stage 12 results

**Choosing the right site and interpreting its signal came apart.** Replay chose the informative site 99.92% of the time and scored 50.00% on the balanced decision test. Each row uses the same donor's observations. The first test lets the learner choose where to probe. The second tests both commands equally at the newly informative site after reversal. Balanced accuracy gives equal weight to staying with food and leaving a trap.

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

In Stage 12 after reversal, learners reached **87.44%** accuracy with their more frequently practiced command and **68.51%** with the less practiced one. Stage 13 tested three schedules on another 32,768 roots. Each schedule used 64 of the same 4,096 probes per continuation.

1. Revisit the other site and choose a random command.
2. Divide scheduled probes equally between sites and choose a random command.
3. Use the same site schedule as in 2 and choose the less practiced command at each site.

**Most of the gain came from scheduling both sites.** After reversal, accuracy on the command least practiced under schedule 1 rose from **68.58%** to **84.87%** under schedule 2 and **86.47%** under schedule 3. Targeting the less used command added **1.60 percentage points** over schedule 2 (paired 95% interval 1.51 to 1.69). That missed the prespecified +5 point target.

Both site-balanced schedules resolved the Stage 12 sham shortfall. The active learner improved and shuffling became more disruptive. There was a trade-off during reversal. Both schedules earned less energy during learning despite identical probe costs. [Interpretation and verification](experiments/13-command-coverage/NOTES.md) · [Full tables](experiments/13-command-coverage/README.md) · [Approved protocol](experiments/13-command-coverage/DESIGN.md)

## Stage 14 · When is another probe worth the cost?

The learner started with a finite reserve. It could redirect up to 64 probes or use none. A small tabular controller learned from survival across practice episodes. On unseen lives, its timing rule stayed frozen while the agent continued learning how to interpret pulses.

**The learner beat an exchanged schedule but failed the full timing test.** Across 32,768 held-out roots in eight contexts, it lived 330.5 bouts longer than a control that copied another agent’s redirect times. It lived 121.0 fewer bouts than the ordinary greedy agent. At the standardized decision on bout 33, the learned rule selected slightly worse moments than random allocation at the same expected rate. In 87.64% of reversal roots, the agent had yet to observe any post-switch feedback. All 149,883 collapses in the learned arm counted.

The difference depended on whether the world changed. In exploratory comparisons over the entire challenge, learned timing gained 3.42 lifetime points over greedy in the reversal branch and lost 9.32 points when control stayed at the original site. [Report and limitations](experiments/14-exploration-and-viability/NOTES.md) · [Paired intervals](experiments/14-exploration-and-viability/README.md)

## Stage 15 · Same reserve, different histories

Stage 15 kept the 144-state budget and replaced one input with the change in reserve over the preceding 12 bouts. At the same current reserve, would the learner explore differently after deterioration, stability or recovery?

**The correct history did not establish a timing advantage.** Exchanging the history code within matched groups gave a reference with the same expected number of redirects. The original code's advantage was −0.0033 percentage points of the next 256 bouts (paired 95% interval −0.0100 to +0.0032). All 524,288 scheduled decisions counted, including 142,034 after collapse and 209,276 with no tokens left.

In exploratory comparisons, changing only the history input from deterioration to recovery changed the action in **54.24%** of supported decisions. Yet the trajectory policy averaged 1,726 bouts alive, compared with 1,832 for the original Stage 14 rule and 1,980 for greedy on the same new roots. Against greedy it gained 1.30 lifetime points after reversal and lost 13.71 in sham. [Interpretation and limits](experiments/15-reserve-trajectory/NOTES.md) · [Full results](experiments/15-reserve-trajectory/README.md)

## Stage 16 · What could the learner compare?

**Stage 16 missed its survival target.** During a decline, the learner compared returns from deliberate detours with returns from ordinary probes. A control shuffled which returns went with which action when computing that comparison. Both policies had 144 timing states and could redirect up to 64 of 4,096 probes.

| Policy | Mean bouts alive | Mean lifetime (% of horizon) | Alive at the end |
| --- | ---: | ---: | ---: |
| A · Correctly paired returns | 1,932.05 | 47.169% | 44.722% |
| P · Shuffled returns | 1,958.84 | 47.823% | 45.375% |

The paired difference **A − P was −0.654 percentage points** of the 4,096-bout horizon. The 95% interval **[−1.623, +0.321]** includes zero. The study required the entire interval to exceed +2 points. A smaller benefit or disadvantage remains possible.

Each policy faced **32,768 fresh starting histories × 8 conditions = 262,144 lives**. Every collapse counted. The interval resamples 128 paired panels, keeping related lives together. [Results](experiments/16-exploration-and-environment/README.md) · [Intervals](experiments/16-exploration-and-environment/intervals.csv) · [Verification](experiments/16-exploration-and-environment/AUDIT.md)

To investigate the [survival result](experiments/16-exploration-and-environment/NOTES.md), the evaluator changed the mapping, waived exploration fees and suppressed redirects in separate copies of the same histories. In 63,576 selected windows after the hidden boundary, decline tracked the mapping under both schedules. In **58,247** of those windows, the agent followed its ordinary choice every time.

That left no deliberate redirect to compare with ordinary probes. **An ordinary choice can still move to the other site.** These windows alone cannot show whether the agent had sampled both sites before the change or whether another probe would have helped. Only 1,298 windows met the complementary schedule-dependent criterion, 13 short of the required minimum. The learner's ability to distinguish causes remains unresolved. [Breakdown](experiments/16-exploration-and-environment/breakdown.csv) · [Protocol](experiments/16-exploration-and-environment/DESIGN.md)

## Stage 17 · Can the agent keep a useful comparison available?

Suppose the last 12 probes visited B once and then A eleven times. Following another proposal for A would remove B from the next window. H can see that B is missing from the last 11 probes and decide whether to spend a token to revisit it.

In the [approved study](experiments/17-preserving-alternative-experience/DESIGN.md), tracking recent physical visits gave no clear recognition advantage over tracking recent redirects. Removing the latest observation of the alternative from a copy of the learner also showed no clear recognition loss. The contribution of that particular observation remains unresolved.

### What happened when the policies swapped roles?

Each comparison began with copies of the agent's state immediately before the hidden boundary. Each copy kept its observations, energy and remaining exploration budget. Either H or A then chose when to explore for the next 48 bouts.

| Policy that built the history | Continue with A | Continue with H |
| --- | ---: | ---: |
| A · Cumulative visits | 1.692 | **5.298** |
| H · Recent visits | **5.233** | 2.311 |

*Net recognition points per 100 assigned pairs. Higher scores indicate more switches specific to a real change.*

**Both mixed sequences scored higher than either uninterrupted policy.** When A took over, a history built by H scored 3.541 points higher than one built by A. When H took over, the same comparison went the other way, by 2.987 points. [Paired comparisons and limits](experiments/17-preserving-alternative-experience/NOTES.md#what-did-the-history-contribute)

The evaluator chose the exact moment of the handoff in both reversal and sham. The agent never chose when to switch policies. Earlier behavior also changed the resources and evidence each copy inherited. Which of these differences explains the gain remains open.

[Stage 18](experiments/18-policy-handoff/README.md) reproduced the crossover on fresh roots. Switching improved net recognition by 3.66 points [3.23, 4.09], while false switches in sham rose by 1.90 points [1.61, 2.20], exceeding the registered +1 ceiling. Independent same-family replacements also improved recognition.

### A question for the ARC-AGI community

**How would you test whether a new policy makes better use of earlier experience, or whether interrupting a familiar routine is enough to improve adaptation?** These results describe the two-site simulation. The connection to ARC-AGI is a shared question about generalization from limited experience. This project has no ARC-AGI benchmark score.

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

The app opens on Stage 9. Select **Stage 17 · Preserving alternatives** and **View archived study** to compare survival curves by condition and see the primary paired interval. Stages 14–16 also use archived studies. Select **Stage 13 · Command coverage** and **Run experiment** to recompute reversal and sham totals. Expand the scheduled changes to see which choices actually changed. Stage 12 compares command histories. Stage 11 displays alarm, deadline and random probe counts. Stage 10 shows the reversal and sham trajectories.

### Verify Stage 21 from published counts

The research tool reconstructs all 30 protected comparisons from integer counts across 128 paired panels. Choose a fresh output directory.

```sh
D=experiments/21-first-contact-and-continued-exploration
cargo run --release --locked --manifest-path research/Cargo.toml --target-dir target -- 21 verify "$D/results" target/stage21-verified
cmp "$D/results/protected.csv" target/stage21-verified/protected.csv
```

The [full reproduction instructions](experiments/21-first-contact-and-continued-exploration/NOTES.md) include the frozen inputs, benchmark and physical trajectory checks.

### Check the Stage 20 intervals

The published integer panel table is enough to reproduce the paired bootstrap without generating new simulated lives. Use a fresh output directory.

```sh
D=experiments/20-temporal-organization
cargo run --release --locked --manifest-path research/Cargo.toml --target-dir target -- 20 intervals "$D/results/panel-contributions.csv" target/stage20-intervals
cmp "$D/results/intervals.csv" target/stage20-intervals/intervals.csv
```

The [full reproduction protocol](experiments/20-temporal-organization/NOTES.md) also covers frozen-table restoration, the fresh-root simulation and physical-encounter verification.

### Reproduce the historical Stage 17 estimate

All experiment code, archive processing, statistics and trace replay use Rust. The [research tools](research/README.md) build separately so the simulation engine keeps its standard-library build.

```sh
cargo build --release --locked --manifest-path research/Cargo.toml --target-dir target
target/release/research 17 primary
```

This reconstructs recognition from the recorded visits, survival and choices, then resamples whole panels. The expected H minus A estimate is **+0.619 points [0.351, 0.896]**. The interval falls short of the registered +1 point margin.

### Rebuild the Stage 17 analysis

Use a new directory for each run. The commands below verify the archive, replay the sampled histories and reconstruct all 2,787 intervals from the raw records. The generated Markdown uses a compact table format. The [published report](experiments/17-preserving-alternative-experience/README.md) retains the original figures and interpretation.

```sh
D=experiments/17-preserving-alternative-experience
target/release/research 17 verify
target/release/research 17 trace
target/release/research 17 analyze "$D/data" target/check17
cmp "$D/dashboard.csv" target/check17/dashboard.csv
cmp "$D/survival.csv" target/check17/survival.csv
```

For a fresh simulation, follow the [Stage 17 reproduction instructions](experiments/17-preserving-alternative-experience/NOTES.md#reproduction), the [Stage 16 reproduction instructions](experiments/16-exploration-and-environment/NOTES.md#reproduction), the [Stage 15 reproduction instructions](experiments/15-reserve-trajectory/NOTES.md#reproduction), the [Stage 14 reproduction instructions](experiments/14-exploration-and-viability/NOTES.md#reproduction), the [Stage 13 reproduction instructions](experiments/13-command-coverage/NOTES.md#reproduction) or the [Stage 12 instructions](experiments/12-command-and-pulse/NOTES.md#reproduction). The [Stage 11 notes](experiments/11-revisiting-alternatives/NOTES.md#reproduction) also include full export commands.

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

Stage 10 uses fixed seed blocks and exports frozen assay summaries, online probe counts, and a trace audit. The deterministic engine and exports use Rust. The Rust archive tools reproduce the paired intervals.

```sh
cargo build --release --locked --bin embodied-mind-rust
cargo build --release --locked --manifest-path research/Cargo.toml --target-dir target
target/release/research 10 collect target/stage10
target/release/research 10 trace target/stage10
target/release/research 10 analyze target/stage10 target/check10
```

Use `target/release/embodied-mind-rust --stage 10 --acquisition --trace-seed N` to audit one root in the approved range 20000–52767.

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
| 17 | [Can the agent keep an alternative available for comparison?](experiments/17-preserving-alternative-experience/NOTES.md) · [Tables](experiments/17-preserving-alternative-experience/README.md) · [Approved design](experiments/17-preserving-alternative-experience/DESIGN.md) |
| 18 | [Why does switching policies help?](experiments/18-policy-handoff/README.md) · [Approved design](experiments/18-policy-handoff/DESIGN.md) · [Reproduction](experiments/18-policy-handoff/NOTES.md) |
| 19 | [Responsiveness and reversal–sham discrimination](experiments/19-responsiveness-and-discrimination/README.md) · [Exploratory fixed-controller contrasts and independent audit](experiments/19-responsiveness-and-discrimination/CLARIFICATIONS.md) |
| 20 | [Temporal organization of exploration opportunities](experiments/20-temporal-organization/README.md) · [Approved design](experiments/20-temporal-organization/DESIGN.md) · [Reproduction](experiments/20-temporal-organization/NOTES.md) |
| 21 | [First contact and continued exploration](experiments/21-first-contact-and-continued-exploration/README.md) · [Approved design](experiments/21-first-contact-and-continued-exploration/DESIGN.md) · [Protected comparisons](experiments/21-first-contact-and-continued-exploration/TABLES.md) · [Reproduction](experiments/21-first-contact-and-continued-exploration/NOTES.md) |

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
| [`maintenance.rs`](src/probing/discovery/revisit/pulse/viability/trajectory/attribution/maintenance.rs) | Stage 17 recency, paired choices, exchanged schedules, policy crossovers and record omissions |
| [`src/main.rs`](src/main.rs) | Experiment CLI and CSV output |
| [`src/bin/desktop.rs`](src/bin/desktop.rs) | egui desktop runner |
| [Rust research tools](research/README.md) | Collection, trace replay, paired intervals and reproducibility checks |
| [`experiments/`](experiments/) | Study methods, archived runs, and analysis |

In the delayed-bait arena, controllers share one exogenous noise field within each seed. M4 disengages at 12 units of accumulated evidence and avoids the cell for 20 ticks. The fixed-dwell controls share the avoidance window. Episode fields include `ticks_alive`, which counts ticks started alive including the fatal tick, and `early_nutrient_departures`, which counts exits before the first payout. Encounters that end before a payout because of collapse or the horizon are recorded as censored.

## Further reading

Francisco J. Varela, Evan Thompson and Eleanor Rosch, *The Embodied Mind: Cognitive Science and Human Experience*, revised edition, MIT Press. Start with [the guide to Bittorio](docs/bittorio.md) alongside chapter 8, pp. 154–156. See p. 173 for embodied action and chapter 9, pp. 205–206 for viability. The [research map](docs/research-questions.md) links each question to its experimental controls and limitations.

The project is distributed under the [MIT License](LICENSE).
