# Enactive Probing

**When the world changes without warning, can an agent afford to keep checking the alternative?**

Enactive Probing studies how simple learners discover change when exploration costs energy. In a simulated environment, a learner probes two sites for food. Only one site gives a useful signal in response to a chosen action. The informative site can change without warning.

**Latest result · [Stage 21](#stage-21-results)** — Extra chances to explore after first contact helped distinguish real changes from stable conditions. False alarms also increased, and no intervention passed all safeguards.

The simulations run locally in deterministic Rust with fixed seeds. No language model or external service is required.

[Illustrated guide](docs/understanding-enactivism.md) · [Stage 22 design](#stage-22-design) · [Research questions](docs/research-questions.md) · [21 completed stages](#research-record) · [Local setup](#local-setup)

## A quick guide to enactivism

**Can a fingertip detect a circle?**

A fingertip resting on a cup touches a small part of the rim. Following the edge reveals the curve. Returning to the starting point completes the outline.

![A fingertip touches one point, follows the rim through a curve and completes a circle.](docs/illustrations/perception-and-action.png)

*Conceptual illustration · The rim guides the movement. The movement reveals the shape.*

In the enactive account developed in *The Embodied Mind*, perception takes shape through ongoing interaction between an organism and the world.

**How does movement matter in the simulation?** At the informative site, the same signal can suggest food after a left probe and a trap after a right probe. The learner must decide whether to stay or leave before the outcome arrives.

| Concept | The intuition | Findings |
| --- | --- | --- |
| **Embodied action** | The action gives the signal meaning. | [Stage 12](experiments/12-command-and-pulse/NOTES.md) · After reversal, balanced stay-or-leave accuracy was **78%** with commands and **50%** without. A passive copy with correct commands matched the learner exactly. |
| **Structural coupling** | Each choice shapes the next encounter. Feedback guides later choices. | [Stage 10](experiments/10-self-directed-reversal/README.md) · When the informative site switched, **88.82%** of learners never tried the alternative in 4,096 opportunities. |
| **Viability** | Probing costs energy. Running out ends the chance to learn anything else. | [Stage 16](experiments/16-exploration-and-environment/NOTES.md) · Matching actions to payoffs during a decline gave **no clear survival advantage** over shuffled pairings. |

**Why keep checking the other site?** Repeated success at one site can leave a learner with no recent evidence about the alternative. [Stage 17](#stage-17-results) tested whether recent visits help detect change.

The simulator defines the costs of action and the conditions for survival. Whether an agent can develop an independent sense of what matters remains open.

[Bittorio](docs/bittorio.md) · [Glossary](docs/glossary.md) · [Stages 10–14 review](reviews/stages-10-14/README.md)

## Stage 21 results

**When does extra access to the alternative help most?** Stage 21 compared two phases of exploration, separated by the first completed observation at the alternative site. A timing controller could spend a token to redirect a probe. Restricted access (E) allowed redirects at five fixed times. Unrestricted access (U) allowed a request at every decision. The first letter covers the period through first contact. The second covers the remaining time.

Each starting history continued in two worlds. In **reversal**, the informative site changed. In **sham**, the informative site stayed the same. **Discrimination** is the percentage of assigned cases switching preference in reversal minus the percentage switching in sham, measured after 48 bouts. A switch required an initial preference for the old site, feedback at the alternative and a final preference for the alternative. Deaths and ties earned zero switch credit.

| When unrestricted access was available | Switch after reversal | Switch in sham | Discrimination |
|---|---:|---:|---:|
| **EE** · Neither phase | 1.012% | 0.056% | 0.957 points |
| **UE** · Through first feedback only | 1.073% | 0.058% | 1.015 points |
| **EU** · After first feedback only | 4.860% | 1.439% | 3.421 points |
| **UU** · Both phases | 5.295% | 1.412% | 3.882 points |

*Each row covers 524,288 paired assignments. Rates and differences are rounded independently.*

Access after first contact (EU) improved discrimination by **2.406 percentage points** over access through first contact alone (UE). The adjusted 99.8333% interval was **+2.094 to +2.721**. Both EU and UU exceeded the false-alarm limit. Neither established acceptable lifetime preservation in sham.

All 4,194,304 assigned continuations counted, including collapses. A controller could decline a redirect, and ordinary choices could reach either site. The comparison measures the effect of permission. The contribution of individual repeat visits remains open.

[Stage 21 report](experiments/21-first-contact-and-continued-exploration/README.md) · [Measurements and checks](experiments/21-first-contact-and-continued-exploration/TABLES.md) · [Reproduce the comparisons](#verify-stage-21-from-published-counts)

## Stage 22 design

**Does replacing the timing controller change the benefit of continued exploration?** The [Stage 22 design](experiments/22-controller-replacement-and-continued-exploration/DESIGN-v0.2.md) compares restricted access (EE) with continued access after first contact (EU). Four conditions separate the effects of replacing a controller and changing the rule for timing exploration.

- Continue with the original controller.
- Switch between the original cumulative-visit and recent-visit controllers.
- Replace the controller with an independently trained version from the same family.
- Replace the controller with an independently trained version from the other family.

The planned comparison measures changes in discrimination, false alarms and survival.

**Stage 21 remains the latest completed experiment.** Stage 22 awaits separate authorization for prospective collection.

### Verification before collection

A [Lean 4 proof](formal/Proofs.lean) checks the algebra behind the planned comparisons. The [independent audit](docs/ep-01-independent-audit.md) identified a separate risk. Exchanging two contributions can preserve a correct total while assigning the wrong value to each component. [Synthetic Rust tests](formal/ep01-v02/README.md) check the individual coefficients and deliberately introduce such errors. The checks establish no experimental outcome.

## Stage 20 results

**Does the spacing of five exploration opportunities matter?** Each schedule started from a copy of the same learner. The controller could accept or decline each offer. The first and last offers stayed fixed. The preference test took place after 48 bouts, before the next pulse.

Even spacing versus the average of two irregular schedules changed discrimination by **+0.028 percentage points** (adjusted interval −0.011 to +0.067). Short outer gaps versus long outer gaps changed discrimination by **+0.033 points** (−0.012 to +0.079). Both differences fell inside the ±1-point practical band set before the run.

The unrestricted controller switched more often in both worlds. The reversal–sham difference was **3.760 points**, compared with **0.872–0.916** across the five-offer schedules. Unrestricted access also changed the number of available opportunities. All 4,194,304 assigned continuations counted, including collapses. [Full results and safeguards](experiments/20-temporal-organization/README.md) · [Numbers and denominators](experiments/20-temporal-organization/TABLES.md)

## Stage 19 · Responsiveness and discrimination

[Stage 19](experiments/19-responsiveness-and-discrimination/README.md) reanalyzed the Stage 18 records. Replacing the timing controller with a controller from the other family raised switching by **5.502 percentage points in reversal** and **1.900 points in sham**. Discrimination increased by **3.602 points** (paired 95% interval +3.183 to +4.033). The analysis was exploratory. Differences in the evidence gathered along each path limit conclusions about the interpretation of identical observations. [Denominators and independent checks](experiments/19-responsiveness-and-discrimination/CLARIFICATIONS.md)

## Stage 18 · Controller replacement

[Stage 18](experiments/18-policy-handoff/README.md) repeated the Stage 17 crossover on fresh starting histories. Net recognition improved by **3.656 points** (paired 95% interval +3.233 to +4.094). False switches in sham rose by **1.900 points** (+1.609 to +2.202), exceeding the registered +1-point ceiling. All subsequent comparisons in Stage 18 remain exploratory, including the gain from an independently trained replacement within the same family.

Net recognition scores the joint pattern of preferences in a pair of worlds. Stage 19 discrimination uses the two switch rates separately. The measures can differ when one copy dies or has no strict preference.

## Stage 17 results

**Tracking recent visits improved recognition by 0.619 points, below the target set before the experiment.** The experiment changed one input in a 144-state timing table. H checks whether the agent visited the alternative in the last 11 probes. A checks for at least eight visits to the alternative in total.

Each history had two continuations. In **reversal**, the informative site changed without warning. In **sham**, the informative site stayed the same. After 48 bouts, a preference test recorded which site the agent would choose before seeing the next pulse.

| Policy | Ready before a possible change | Net recognition at 48 bouts | Mean bouts alive | Collapses |
| --- | ---: | ---: | ---: | ---: |
| H · Recent visits | 23.415% | 2.311 points | 1,967.79 | 142,545 |
| A · Cumulative visits | 16.433% | 1.692 points | 1,911.75 | 146,156 |

A **ready** agent was alive, had a redirect token left and had sampled both sites using both ordinary probes and redirects across the last 12 bouts.

**Net recognition** counts pairs that switched after a real change and kept the old preference in sham, then subtracts pairs with the opposite pattern. The score is the difference per 100 assigned pairs. A switch required an initial preference for the old site, a visit to the alternative and a subsequent preference for the alternative. All other pairs, including ties and deaths before assessment, scored zero.

The paired 95% interval for H − A was **+0.351 to +0.896 points**. The approved test required the entire interval above +1. All further comparisons are exploratory, including the [policy crossover](#what-happened-when-the-policies-swapped-roles).

H lived about 56 bouts longer than A on average. A simple rule that automatically revisited a missing alternative lived longer than either learner, averaging **2,222.63 bouts**. The evidence was inconclusive on whether H preserved the capacity to explore again in both conditions.

The study evaluated eight policies on 32,768 fresh starting histories in eight conditions each. All **2,097,152 lives** counted, including **1,151,168 collapses**. [Full results](experiments/17-preserving-alternative-experience/README.md) · [Interpretation](experiments/17-preserving-alternative-experience/NOTES.md) · [Verification](experiments/17-preserving-alternative-experience/AUDIT.md)

## The task

The probing experiments use two sites, A and B. At either site the agent can issue a left or right command. The response is a single bit called a **pulse**.

At one site, interpreting the pulse depends on the command. For example, under one mapping, a pulse of 1 after a left probe suggests food. The same pulse after a right probe suggests a trap. Noise flips the pulse one time in eight on average. At the other site, a hidden random command replaces the agent's command in the response rule.

After the initial learning period, the site that responds to the agent's command can change. Two continuations start from the same learned state. In **reversal**, control moves to the other site. In **sham**, control remains at the original site. Transfer tests record decisions on new layouts without updating the learner. During a live episode, the agent can still learn from each probe.

## What changed across experiments

- **Stage 10 · A learned preference can block discovery.** After reversal, 88.82% of learners never probed the alternative in 4,096 opportunities. [Results](experiments/10-self-directed-reversal/README.md)
- **Stage 11 · A small exploration budget broke that pattern.** Redirecting 64 of 4,096 probes raised the retained switch rate from 0.74% to 89.25% with surprise timing and 89.26% with random timing. Both schedules reached equivalent final performance within the prespecified margin. Passive observers reproduced almost all switches. [Results and limitations](experiments/11-revisiting-alternatives/NOTES.md)
- **Stage 12 · How did the learner use the pulse?** Each learner received the same site, command and pulse. The test compared decisions across five versions of the learning history. [Protocol](experiments/12-command-and-pulse/DESIGN.md)

## Stage 12 results

**Accurate site selection did not guarantee accurate signal interpretation.** Replay chose the informative site 99.92% of the time and scored 50.00% on the balanced decision test. Each row uses the same donor's observations. The first test lets the learner choose where to probe. The second tests both commands equally at the newly informative site after reversal. Balanced accuracy gives equal weight to staying with food and leaving a trap.

| Learning history | Chose informative site | Matched decision accuracy |
| --- | ---: | ---: |
| Active learner with recorded commands | 99.99% | **77.98%** |
| Observer with command labels shuffled within site and phase | 98.79% | 58.09% |
| Replay with independent command labels | 99.92% | 50.00% |
| Observer with command labels removed | 99.99% | 50.00% |
| Passive copy given the executed commands | 99.99% | **77.98%** |

Across **32,768 independent seeds**, correct historical pairing improved accuracy over shuffled labels by **19.89 percentage points** (paired 95% bootstrap interval 19.71 to 20.06). The passive copy reproduced every active count and decision. For this learner, a complete labelled record was sufficient to reconstruct the behavior. Whether an observer could independently generate that useful history remains open. [Full tables and controls](experiments/12-command-and-pulse/README.md)

**Two limits matter.** Shuffled reversal accuracy was 58.09%, outside the prespecified 45–55% chance band. In sham, the advantage over shuffled labels was **4.29 points** (95% interval 4.19 to 4.38), below the +5 target. At the original informative site, 18,057 learners had used only one command. That left few distinct labels for the shuffle to exchange. [Interpretation and audit](experiments/12-command-and-pulse/NOTES.md)

## Stage 13 · Where to spend 64 probes

In Stage 12 after reversal, learners reached **87.44%** accuracy with the more frequently practiced command and **68.51%** with the less practiced one. Stage 13 tested three schedules on another 32,768 roots. Each schedule used 64 of the same 4,096 probes per continuation.

1. Revisit the other site and choose a random command.
2. Divide scheduled probes equally between sites and choose a random command.
3. Use the same site schedule as in 2 and choose the less practiced command at each site.

**Most of the gain came from scheduling both sites.** After reversal, accuracy on the command least practiced under schedule 1 rose from **68.58%** to **84.87%** under schedule 2 and **86.47%** under schedule 3. Targeting the less used command added **1.60 percentage points** over schedule 2 (paired 95% interval 1.51 to 1.69). That missed the prespecified +5 point target.

Both site-balanced schedules resolved the Stage 12 sham shortfall. The active learner improved and shuffling became more disruptive. There was a trade-off during reversal. Both schedules earned less energy during learning despite identical probe costs. [Interpretation and verification](experiments/13-command-coverage/NOTES.md) · [Full tables](experiments/13-command-coverage/README.md) · [Approved protocol](experiments/13-command-coverage/DESIGN.md)

## Stage 14 · When is another probe worth the cost?

The learner started with a finite reserve and could redirect up to 64 probes. A small tabular controller learned from survival across practice episodes. On unseen lives, the timing rule stayed frozen while the agent continued learning how to interpret pulses.

**The learner beat an exchanged schedule but failed the full timing test.** Across 32,768 held-out roots in eight contexts, the learner lived 330.5 bouts longer than a control that copied another agent’s redirect times. The ordinary greedy agent lived 121.0 bouts longer than the learner. At the standardized decision on bout 33, the learned rule selected slightly worse moments than random allocation at the same expected rate. In 87.64% of reversal roots, the agent had yet to observe any post-switch feedback. All 149,883 collapses in the learned arm counted.

The difference depended on whether the world changed. In exploratory comparisons over the entire challenge, learned timing gained 3.42 lifetime points over greedy in the reversal branch and lost 9.32 points when control stayed at the original site. [Report and limitations](experiments/14-exploration-and-viability/NOTES.md) · [Paired intervals](experiments/14-exploration-and-viability/README.md)

## Stage 15 · Same reserve, different histories

Stage 15 kept the 144-state budget and replaced one input with the change in reserve over the preceding 12 bouts. At the same current reserve, would the learner explore differently after deterioration, stability or recovery?

**The correct history did not establish a timing advantage.** Exchanging the history code within matched groups gave a reference with the same expected number of redirects. The original code's advantage was −0.0033 percentage points of the next 256 bouts (paired 95% interval −0.0100 to +0.0032). All 524,288 scheduled decisions counted, including 142,034 after collapse and 209,276 with no tokens left.

In exploratory comparisons, changing only the history input from deterioration to recovery changed the action in **54.24%** of supported decisions. Yet the trajectory policy averaged 1,726 bouts alive, compared with 1,832 for the original Stage 14 rule and 1,980 for greedy on the same new roots. Compared with the greedy baseline, the trajectory policy gained 1.30 lifetime points after reversal and lost 13.71 in sham. [Interpretation and limits](experiments/15-reserve-trajectory/NOTES.md) · [Full results](experiments/15-reserve-trajectory/README.md)

## Stage 16 · What could the learner compare?

**Stage 16 missed the survival target.** During a decline, the learner compared returns from deliberate detours with returns from ordinary probes. A control shuffled which returns went with which action when computing that comparison. Both policies had 144 timing states and could redirect up to 64 of 4,096 probes.

| Policy | Mean bouts alive | Mean lifetime (% of horizon) | Alive at the end |
| --- | ---: | ---: | ---: |
| A · Correctly paired returns | 1,932.05 | 47.169% | 44.722% |
| P · Shuffled returns | 1,958.84 | 47.823% | 45.375% |

The paired difference **A − P was −0.654 percentage points** of the 4,096-bout horizon. The 95% interval **[−1.623, +0.321]** includes zero. The study required the entire interval to exceed +2 points. A smaller benefit or disadvantage remains possible.

Each policy faced **32,768 fresh starting histories × 8 conditions = 262,144 lives**. Every collapse counted. The interval resamples 128 paired panels, keeping related lives together. [Results](experiments/16-exploration-and-environment/README.md) · [Intervals](experiments/16-exploration-and-environment/intervals.csv) · [Verification](experiments/16-exploration-and-environment/AUDIT.md)

To investigate the [survival result](experiments/16-exploration-and-environment/NOTES.md), the evaluator changed the mapping, waived exploration fees and suppressed redirects in separate copies of the same histories. In 63,576 selected windows after the hidden boundary, decline tracked the mapping under both schedules. In **58,247** of those windows, the agent followed the ordinary choice every time.

That left no deliberate redirect to compare with ordinary probes. **An ordinary choice can still move to the other site.** These windows alone cannot show whether the agent had sampled both sites before the change or whether another probe would have helped. Only 1,298 windows met the complementary schedule-dependent criterion, 13 short of the required minimum. The learner's ability to distinguish causes remains unresolved. [Breakdown](experiments/16-exploration-and-environment/breakdown.csv) · [Protocol](experiments/16-exploration-and-environment/DESIGN.md)

## Stage 17 · Can the agent keep a useful comparison available?

**Illustrative example.** A sequence of 12 probes visits B once and then A eleven times. Another probe at A would remove B from the next window. H can detect the absence of B from the last 11 probes and decide whether to spend a token on a return visit.

In the [approved study](experiments/17-preserving-alternative-experience/DESIGN.md), tracking recent physical visits gave no clear recognition advantage over tracking recent redirects. Removing the latest observation of the alternative from a copy of the learner also showed no clear recognition loss. The contribution of that particular observation remains unresolved.

### What happened when the policies swapped roles?

Each comparison began with copies of the agent's state immediately before the hidden boundary. Observations, energy and remaining exploration budget were identical across copies of each history. Either H or A then chose when to explore for the next 48 bouts.

| Policy that built the history | Continue with A | Continue with H |
| --- | ---: | ---: |
| A · Cumulative visits | 1.692 | **5.298** |
| H · Recent visits | **5.233** | 2.311 |

*Net recognition points per 100 assigned pairs. Higher scores indicate more switches specific to a real change.*

**Both mixed sequences scored higher than either uninterrupted policy.** When A took over, a history built by H scored 3.541 points higher than one built by A. When H took over, the same comparison went the other way, by 2.987 points. [Paired comparisons and limits](experiments/17-preserving-alternative-experience/NOTES.md#what-did-the-history-contribute)

The evaluator chose the exact moment of the handoff in both reversal and sham. The agent never chose when to switch policies. Earlier behavior also changed the resources and evidence each copy inherited. Which of these differences explains the gain remains open.

[Stage 18](experiments/18-policy-handoff/README.md) tested the crossover on fresh starting histories with a separate limit on false switches.

## Local setup

The commands below run from the repository root and require a Rust toolchain supporting the 2024 edition. The engine and CLI use the Rust standard library. The optional desktop interface uses egui through eframe.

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

All experiment code, archive processing, statistics and trace replay use Rust. The [research tools](research/README.md) build separately to keep the simulation engine independent of additional libraries.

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

Stage 6 writes one row per seed, timing condition, and dwell limit, using seeds 3000–3511 by default. Stage 7 writes one row per transfer bout and arm, using acquisition seeds 4000–4511 and transfer seeds 5000–5511 by default. Stage 8 exports transfer and acquisition records under the approved, fixed seed ranges. Stage 9 exports the approved reversal study across five checkpoints or the acquisition audit. The CSVs under `experiments/` are the recorded runs. The commands above write fresh copies to the project root.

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
| 14 | [Can the learner tell when exploration is worth the cost?](experiments/14-exploration-and-viability/NOTES.md) · [Tables](experiments/14-exploration-and-viability/README.md) |
| 15 | [Does the path to the same reserve change when exploration pays?](experiments/15-reserve-trajectory/NOTES.md) · [Tables](experiments/15-reserve-trajectory/README.md) · [Approved design](experiments/15-reserve-trajectory/DESIGN.md) |
| 16 | [Did exploration or the environment drive the decline?](experiments/16-exploration-and-environment/NOTES.md) · [Tables](experiments/16-exploration-and-environment/README.md) · [Approved design](experiments/16-exploration-and-environment/DESIGN.md) |
| 17 | [Can the agent keep an alternative available for comparison?](experiments/17-preserving-alternative-experience/NOTES.md) · [Tables](experiments/17-preserving-alternative-experience/README.md) · [Approved design](experiments/17-preserving-alternative-experience/DESIGN.md) |
| 18 | [Why does switching policies help?](experiments/18-policy-handoff/README.md) · [Approved design](experiments/18-policy-handoff/DESIGN.md) · [Reproduction](experiments/18-policy-handoff/NOTES.md) |
| 19 | [Responsiveness and reversal–sham discrimination](experiments/19-responsiveness-and-discrimination/README.md) · [Exploratory fixed-controller contrasts and independent audit](experiments/19-responsiveness-and-discrimination/CLARIFICATIONS.md) |
| 20 | [Temporal organization of exploration opportunities](experiments/20-temporal-organization/README.md) · [Approved design](experiments/20-temporal-organization/DESIGN.md) · [Reproduction](experiments/20-temporal-organization/NOTES.md) |
| 21 | [First contact and continued exploration](experiments/21-first-contact-and-continued-exploration/README.md) · [Approved design](experiments/21-first-contact-and-continued-exploration/DESIGN.md) · [Protected comparisons](experiments/21-first-contact-and-continued-exploration/TABLES.md) · [Reproduction](experiments/21-first-contact-and-continued-exploration/NOTES.md) |

The [Stage 22 design](experiments/22-controller-replacement-and-continued-exploration/DESIGN-v0.2.md) sits outside the completed record. Each stage requires approval for implementation and collection. The reports link to archived runs, verification records and analyses.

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
| [`handoff.rs`](src/probing/discovery/revisit/pulse/viability/trajectory/attribution/maintenance/handoff.rs) | Stage 18 controller replacements and paired histories |
| [`temporal.rs`](src/probing/discovery/revisit/pulse/viability/trajectory/attribution/maintenance/handoff/temporal.rs) | Stage 20 timing of exploration opportunities |
| [`contact.rs`](src/probing/discovery/revisit/pulse/viability/trajectory/attribution/maintenance/handoff/temporal/contact.rs) | Stage 21 access before and after first contact |
| [`src/main.rs`](src/main.rs) | Experiment CLI and CSV output |
| [`src/bin/desktop.rs`](src/bin/desktop.rs) | egui desktop runner |
| [Rust research tools](research/README.md) | Collection, trace replay, paired intervals and reproducibility checks |
| [`experiments/`](experiments/) | Study methods, archived runs, and analysis |
| [Formal verification](formal/README.md) | Contrast identities, scope of the proofs and links to verification records |

In the delayed-bait arena, controllers share one exogenous noise field within each seed. M4 disengages at 12 units of accumulated evidence and avoids the cell for 20 ticks. The fixed-dwell controls share the avoidance window. Episode fields include `ticks_alive`, which counts ticks started alive including the fatal tick, and `early_nutrient_departures`, which counts exits before the first payout. Encounters that end before a payout because of collapse or the horizon are recorded as censored.

## Further reading

*The Embodied Mind: Cognitive Science and Human Experience*, revised edition, MIT Press. Chapter 8, pp. 154–156, introduces [Bittorio](docs/bittorio.md). Page 173 discusses embodied action. Chapter 9, pp. 205–206, discusses viability. The [research map](docs/research-questions.md) links each question to the corresponding experimental controls and limitations.

The project is distributed under the [MIT License](LICENSE).

The MIT notice also accompanies the shared verification utility in [formal/verify.rs](formal/verify.rs). Keep the copyright and permission notice with copies or substantial portions of the software. Check the source and applicable terms for separately sourced datasets, images and cited works before reuse. This note leaves the existing MIT grant unchanged.
