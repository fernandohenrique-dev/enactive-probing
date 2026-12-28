# Stage 18 · Why does switching policies help?

**Approved v0.2.** The project owner gave written approval for Stage 18 v0.2, including both read-only diagnostics, and authorized implementation and execution in pure Rust on the external drive. All assigned roots remain in the denominator, including collapses. Changes to these decisions require renewed approval.

## What needs explaining

Imagine two copies of the same agent at the same moment. Both have the same observations, learned ordinary choices, energy and tokens. One keeps its rule for when to explore. The other receives a different rule. **Does the second copy recognize a real change more often without making the same mistake in a stable world?** If so, could replacing the rule with any independently trained version do as well?

[Stage 17](../17-preserving-alternative-experience/README.md#sensor-and-history-interventions) missed its primary target. H minus A was +0.619 points [0.351, 0.896], below the required +1. Removing one recent alternative observation had an inconclusive effect. An exploratory result suggests a different question.

| History through b−1 | Continue with A | Continue with H | Change minus continue, paired 95% interval |
| --- | ---: | ---: | ---: |
| A · Cumulative visits | 1.692 | 5.298 | +3.606 [2.900, 4.365] |
| H · Recent visits | 5.233 | 2.311 | +2.922 [2.246, 3.647] |

The descriptive mean gain was about 3.264 points. Each row holds the starting history fixed. Reading down a column instead changes the history under the same reader. Neither history won under both readers. The evaluator also changed the table and the meaning of one input together, exactly at the hidden boundary. The previous data motivate this protocol and contribute **zero** observations to its tests.

The [Bittorio discussion](../../docs/bittorio.md) and the [Stage 14 rationale](../14-exploration-and-viability/DESIGN.md) motivate a narrow question from Varela, Thompson and Rosch. Does what earlier conduct makes available depend on how the agent subsequently acts? Here we can measure history-dependent use of experience, disruption of a routine, and the cost of each. Even a positive result leaves autonomous choice of a handoff, biological autonomy and the emergence of meaning unresolved.

## 1. Keep the agent fixed

Use only the existing A and H learners and [Stage 17 transition and training rules](../17-preserving-alternative-experience/DESIGN.md#3-same-environment-fresh-panels). Both retain exactly **4 × 2 × 2 × 3 × 3 = 144 timing states**, two actions, 288 Q values and 288 counts per table.

| Coordinate | Fixed levels |
| --- | --- |
| Reserve | 1–32, 33–64, 65–128, 129–256 |
| Posted surcharge | 0 or 4 |
| Alternative exposure | One bit relative to the current ordinary proposal. A uses ≥8 cumulative observations at the opposite physical marker including acquisition. H uses ≥1 in the last 11 completed challenge observations. |
| Return comparison | Redirects lower, neutral, ordinary lower, with the existing 12-event decline rule |
| Remaining tokens | 0, 1–16, 17–64 |

Acquisition has 512 protected ordinary bouts outside the recent window. The challenge has 4,096 bouts, starting reserve 64 or 192, cap 256, and 64 nonrenewable redirects. Follow the ordinary proposal or redirect to the opposite marker with its existing pre-indexed command. Debit 2 plus the posted surcharge on redirect. Zero reserve stops the life before feedback. Otherwise decide stay or leave before feedback, learn from the revealed outcome even on leave, settle ±12 on stay and zero on leave. Include fatal attempts. Never revive a dead agent.

Train on the inherited survival reward with zero initialization, discount 0.995, step size n^(−0.6) and exploration 0.10. Only the timing values and counts carry across practice lives. Freeze them after 256 lives. Continue ordinary learning on actual received feedback. Ties and empty budgets force follow. No new state, counter, clock, memory, choice of controller, extra probe, reward, learning rule or decision head. M4 remains a historical reference. All copies and interventions belong to the evaluator. Each live copy consults only one frozen table and one bit per decision.

## 2. Pair the histories and the replacements

Reserve 128 independent panels. In panel i use 256 fresh practice roots starting at 600000 + 256i and 256 held-out roots starting at 640000 + 256i. Use assignment keys 2100000 + i and 2200000 + i respectively. Train A and H on the same practice schedule. Train independent replicas A′ and H′ on a second shared practice schedule starting at 680000 + 256i with key 2300000 + i. Each replica has the same training budget. The extra practice lives are for control tables only. No table sees both schedules. Verify disjoint root and assignment namespaces after approval and before collection.

Within each practice schedule use eight roots in each of the 32 direction × polarity × initial reserve × price × branch cells. Within each test panel assign 64 roots per physical direction × polarity cell. This gives 32,768 test roots, 16,384 each for A→B and B→A. These labels describe physical markers. Policy A can build a history in either direction. Keep the acquisition marker **old** in every branch, even after reversal.

Each test root supplies four reserve × price settings and two paired worlds per setting. There are **131,072 assignments and 262,144 lives per full sequence**. Use a silent b uniform over 1–256 under the inherited convention. Reverse at b in one world and keep the old mapping in sham. Share pre-indexed layouts, fair bait, noise 1/8, shadows, site commands, ties and practice exploration across applicable comparisons. No random stream advances as a function of an intervention.

Build two actual prefixes, one under each policy. Immediately before decision b copy each prefix into both worlds and all continuations. Preserve the full ordinary counts, physical visits, recent events, reserve, tokens and all other live state. No pooling between prefixes. Branches must agree exactly through b−1 and on decision b before the first possibly changed pulse. Death before b yields a terminal record in every continuation.

| Prefix X | Stay with X | Other family Y | Independent same family X′ | Independent other family Y′ |
| --- | --- | --- | --- | --- |
| A | AA | AH | AA′ | AH′ |
| H | HH | HA | HH′ | HA′ |

Use the named continuation from b to challenge end. Compare each row on identical prefixes. The primed pair holds novelty and practice schedule constant while changing family. Comparing X′ to X estimates the effect of replacing the trained instance within family. No evaluator label, branch, donor identity, boundary cue or copy outcome is an input.

## 3. Define success before looking

At b, b+12, b+48, b+256 and challenge end use the same frozen, read-only 32-scene ordinary assay. Count choices of the physical new marker before any assay pulse or timing override. Fewer than 16 is strict old, more than 16 strict new. A tie is neither. Assays never train, charge, move the clock or change future draws.

At **b+48** require strict old at b and both worlds alive before the checkpoint. A switch requires completed feedback at the new site during b through b+47 and strict new preference at the checkpoint. Score +100 for reversal switch with sham strict old, −100 for sham switch with reversal strict old, zero otherwise. Keep deaths, ties, no visits, exhaustion, both switching and no initial preference in the assigned denominator. Apply the same rule with the appropriate visit window at secondary times.

Let XY denote the mean score for prefix X followed by Y. Compute all differences within assignment before averaging.

- **Primary** C = [(AH − AA) + (HA − HH)] / 2. It is half the interaction between prefix and continuation with sign chosen for crossover benefit. Report both terms and the same-reader comparisons HA − AA and AH − HH.
- **Specificity** F = [(AH′ − AA′) + (HA′ − HH′)] / 2. Report both terms. Generic replacement G = [(AA′ − AA) + (HH′ − HH)] / 2. Verify that the independent cross-family gain relative to uninterrupted play equals F + G. Report C − (F + G) to expose sensitivity to the training draw.
- **Safeguards** use the same crossed-minus-uninterrupted contrast as C for positive scores alone, sham false switches, survival at b+48 and lifetime. Repeat for F against its corresponding independent controls. A sham false switch counts whenever initial preference was old and sham switches, regardless of reversal death. Report sham deaths separately. Lifetime is 100 × attempted bouts / 4,096 per life, including all fatalities. Report reversal and sham separately.

## 4. Locate the source of the gain

The short diagnostic copies end before decision b+48. No training or adaptation of the timing policy occurs. Keep the full assigned denominator for every contrast. The two read-only diagnostics use recorded states from existing sequences. They have no decision thresholds and add no learned capacity, training lives, rewards, sensory inputs or executed probes. The following tests cannot rescue a failed primary comparison.

### Is changing the input enough?

For each actual prefix X, evaluate the following four lookups from b through b+47. Recompute the bit relative to each copy's own current proposal using its own evolving records.

| Lookup | Frozen table | Exposure rule |
| --- | --- | --- |
| 00 | X | X |
| 01 | X | Y |
| 10 | Y | X |
| 11 | Y | Y |

Reuse the uninterrupted and crossed records for 00 and 11. Report 01−00 and 11−10 for the input, 10−00 and 11−01 for the table, and 11−10−01+00 for their interaction. Average equally over prefix families and show both families separately. Verify both paths sum to C. Call a component consistently beneficial only if both of its ordered increments clear +0.5 points. If only the joint change works, report the interaction and the uncertainty of each increment. The hybrids expose tables to inputs with different training meanings. They test lookup sensitivity and cannot establish independent psychological mechanisms.

Record the first action disagreement against 00 on the still-identical history, both exposure values, table gaps, row counts, ties, tokens, direction of action change, marker reached and feedback availability. Report unsupported lookups with either action untried. Partition assigned score differences by first disagreement at offsets 0–11, 12–47 or never, with separate unavailable cases. Identical actions throughout must give identical trajectories and scores. Record ordinary versus redirected visits, paid cost, new-site samples, preference changes without visits, and stay/leave accuracy after probing. Distinguish alive-and-correct over all assigned lives from accuracy among survivors.

### Does the timing decision directly use observations from before the handoff?

On the still-identical history immediately before the first action disagreement, repeat each reader's lookup twice using its own frozen table and exposure rule. Apply this to each comparison against 00 above and to each named replacement against its uninterrupted continuation. The first lookup uses the full exposure history. The second excludes observations completed before b from the exposure calculation only. For A, subtract all acquisition and pre-b challenge observations before applying the cumulative threshold. For H, use the eligible post-b entries among the last 11 completed challenge observations, without filling vacated slots. Evaluate both using the same current ordinary proposal and the same reserve, price, return comparison and token count. Apply the existing tie and empty-budget rules. Record the full and restricted bit, raw table preference and effective timing recommendation for each reader. Count bit flips and effective decision flips separately and record whether the original disagreement remains under the two restricted lookups. These are evaluator queries on the recorded state. They never substitute an action or change an observation, trajectory or random draw.

Classify each lookup by whether fewer than 11 or at least 11 post-b challenge observations have completed before it. Once 11 have completed, H's full and restricted exposure inputs must match. A can still depend on cumulative experience from before b. To assess later disagreement even for pairs that diverged early, also query both readers on each recorded uninterrupted state through b+47 once its recent window contains 11 post-b observations. Use the same full and restricted lookups on that shared state. Label these as comparisons on the uninterrupted trajectory. Report later disagreements that survive restricting both readers, and later disagreements sensitive to A's cumulative input. Other coordinates can still reflect earlier experience. The diagnostic measures direct sensitivity to the exposure bit at a fixed state.

For each comparison and world, report the proportion of all assigned cases with a first disagreement and with each type of flip. At the later lookups, report assignment-level occurrence and the number of eligible snapshots. List unavailable reasons separately, including a dead prefix, a lookup ending at death or the cutoff before any disagreement, and failure to reach 11 completed observations for the later check. Distinguish a live trajectory with no disagreement through the cutoff from an early terminal trajectory. Show rates conditional on an available lookup alongside the assigned-denominator rates. Unavailable lookups receive no event credit and are never recorded as observed agreements.

### How much does each replacement change the action recommendation?

For each actual prefix X, take the recorded states immediately before every pre-handoff challenge decision and the common boundary state just before decision b and any reversal feedback. Query X, Y, X′ and Y′ on each identical state using each policy's own frozen table and exposure rule. Query each shared state once across the two worlds. Compare each replacement against X and directly compare the two independent replacements. Report the earlier snapshots and the boundary snapshot separately so that long prefixes do not dominate the boundary comparison. Acquisition contributes only through the recorded state, with no additional recommendations sampled during acquisition.

Report raw preference and effective recommendation disagreement rates, including follow → redirect and redirect → follow. Record each policy's exposure bit, counts for both actions in the queried row, whether either action was untried, the value gap, ties and the exact remaining exploration budget. Summarize disagreements by both-lookups-supported versus either unsupported, tie status and token band, distinguishing zero tokens. Report available snapshots and assignments, full-assignment rates of any disagreement for each comparison, and snapshot rates conditional on availability. For the boundary summary keep dead prefixes in the assigned denominator and report their unavailable lookups separately. Report paired differences in disagreement rates between independent cross-family and same-family replacements by prefix family and physical reversal direction. Use these summaries to assess whether the family-specific outcome accompanies a larger change in action recommendations. The comparison is descriptive and adds no criterion for a family-specific effect.

### Do inherited resources account for the pattern?

For each matched A/H pair alive before b, repeat the four unprimed sequences with both starting reserves set to their smaller actual value and both budgets set to their smaller remaining token count. Keep the observed history, initial preference, 12-event record and price intact. Apply this external restriction once before lookup, outside the return ledger. No refunds, extra observations or revival. If either prefix is dead, leave all four originals unchanged. Report the assignment count, actual reductions, changed bins and overlap by panel.

Compare C to the resulting C_floor by paired subtraction. Also report both contrasts on the identical both-alive set, assigning zero elsewhere. Require at least 1% of assignments with a real reduction spread over ≥64 panels for a resource interpretation. A loss above 0.5 points supports sensitivity to inherited resources. A residual above 1 point on the both-alive contribution supports a crossover under common starting resources. Flooring can change subsequent behavior and creates unusual histories. A residual may reflect ordinary counts, recent events or other accumulated differences. It cannot isolate the value of a particular memory.

### Does the boundary have to be known to the evaluator?

Compare equal planned exposures to Y at offsets 0–11 versus 12–23, returning to X outside each window. Both schedules use the original b+48 endpoint and paired sham. Also report each against uninterrupted X. Death prevents subsequent actions and never changes eligibility. Report realized bouts and charges. An early-minus-delayed advantage above 0.5 points supports timing sensitivity. A delayed gain above 0.5 points shows some benefit survives a 12-bout delay. Both schedules still use b and differ in recovery time. Neither tests self-initiated switching.

## 5. Inference and interpretation

Use 10,000 paired whole-panel bootstrap draws of 128 panels with replacement, PCG64 seed 182016, identical draws across all measures. Use linear 2.5th and 97.5th percentiles. Keep each panel's training tables, replicas, roots, settings, copies and worlds together. Compute ratios from resampled totals. Undefined support stays unavailable. Implement all collection, auditing, inference and reporting in Rust. Archive panel contributions and draw checks so the intervals can be reproduced independently.

Intervals are pointwise. Use strict inequalities on unrounded limits in the order below. One recognition point corresponds to one additional net success per 100 assignments. A half point is the minimum diagnostic difference of interest. The lifetime tolerance of two points is 81.92 bouts. These are proposed practical margins, with no guarantee of power.

| Order | Claim | Required 95% interval limits |
| --- | --- | --- |
| 1 | Replicated crossover | C lower > +1 point and both row gains lower > 0 |
| 2 | More successful recognition | Positive component lower > 0, sham false-switch upper < +1 and both branch survival differences at +48 lower > −2 |
| 3 | Viability preserved | Lifetime lower > −2 separately in reversal and sham |
| 4 | Advantage specific to the other family | F lower > +1, both primed row differences lower > 0 and the same safeguards in rows 2–3 for F |

Stop confirmatory interpretation at the first missed row. Publish every row and mark later findings exploratory. If C's upper limit is ≤+1 the targeted gain is ruled out at this resolution. If it straddles +1 the result is inconclusive. A one-sided benefit cannot establish reciprocal improvement. A rise driven by fewer negative scores alone cannot establish improved recognition. Survival losses remain a cost even when the recognition score rises.

A positive G with lower limit >+0.5 and F entirely inside ±0.5 would support generic replacement at this resolution. Both effects can coexist. Failure to detect F alone does not establish equivalence. For all diagnostic margins “above” means the lower limit clears the margin. Report direction-specific C and F, their A→B minus B→A intervals, polarity, price, reserve and boundary quartiles. Claim directional equivalence only for intervals wholly inside ±2 points and report directional superiority separately. No subgroup replaces the pooled result.

## 6. Audit and approval

Before any full run after approval, validate identical clone replay, exact 00/11 recovery, branch identity before feedback, no changes during assays, independent table provenance, unchanged model size, arithmetic of both decomposition paths, pre-boundary death, b=1 and b=256, ties, exhausted budgets, fatal debit and settlement. Verify that recorded actions and trajectories agree with the read-only diagnostics enabled and disabled. Check H at 10 and 11 completed post-b observations, the subtraction of acquisition and pre-b visits for A, recovery of each executed policy's recommendation on its own available shared state, and accounting for unavailable lookups. Stop on any mismatch. Use deterministic panel shards on external storage, verify decompressed contents, retain hashes, assignment and death ledgers, panel summaries and complete traces for the lowest held-out root in each direction per panel. Independently reconstruct the primary from visit, lifetime and assay streams. Preserve negative outcomes and report all deviations before interpretation.

### Four decisions requested in writing

1. Approve the reciprocal crossover C at +48 with a +1 point margin, both directions of policy exchange, the sham and survival safeguards, and all assigned roots retained.
2. Approve independent same-family and other-family replacements within each panel to separate general disruption from family-specific benefit.
3. Approve the three short diagnostics for table versus input, common starting resources and equal-duration delayed switching, plus the two read-only refinements for inherited observations and the magnitude of action disagreement.
4. Approve the fresh allocation, paired inference, 144-state ceiling, Rust-only toolchain and external storage plan. The agent never selects the handoff.

**Approval recorded.** The owner approved all four decisions and both diagnostic refinements before implementation or collection.
