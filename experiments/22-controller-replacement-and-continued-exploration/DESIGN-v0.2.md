# Stage 22 · Controller replacement and continued exploration

**Prospective design v0.2 · Pending written approval**

[Previous design](DESIGN.md) · [Accepted EP-01 audit](../../docs/ep-01-independent-audit.md) · [EP-01 verification revision](../../docs/ep-01-verification-v0.2.md) · [Isolated synthetic results](../../formal/ep01-v02/README.md)

Does opening redirect access after the first observation of the alternative improve discrimination more when a different timing controller takes over? How much of that difference remains with an independently trained controller from the same family? What happens to agents that switch incorrectly in a stable world?

This version proposes the hypotheses, contrasts, thresholds, population and validation protocol for review. Written approval of a specific version must be recorded in this document before implementation, fixtures, allocation, benchmarking or collection. No retrospective subgroup work is authorized here.

**Changes since v0.1.** This version specifies independent reconstruction from assignments to estimates, complete online lookup verification, sampled offline reconstruction, mutation tests and distinct decision flags. The scientific hypotheses, architecture, proposed scale, margins, 202 protected intervals, safeguards and interpretive limits are unchanged. The EP-01 v0.2 approval covers only isolated synthetic verification. Stage 22 still requires separate written approval.

## Scientific starting point

The exploratory analysis of [Stage 21 panel totals](../21-first-contact-and-continued-exploration/results/panels.csv) estimated an EU − EE gain of 0.811 discrimination points for uninterrupted controllers and 4.118 for original cross-family replacements. The paired difference was **+3.306 [2.896, 3.726]**. Both real and false switches increased. Among 7,546 EU sham switches at +48, 7,352 had a strict old preference at +256, four still preferred the alternative and 190 had died. This selected cohort cannot establish a survival benefit. These observations motivate the design and contribute zero prospective outcomes.

[Stage 18](../18-policy-handoff/README.md) failed its sham safeguard. [Stage 19](../19-responsiveness-and-discrimination/CLARIFICATIONS.md) remains exploratory, including the +2.834 [0.948, 4.792] fixed-controller history interaction for Q and inconclusive interactions for discrimination and signed recognition. [Stage 20](../20-temporal-organization/README.md) found small differences among five-slot schedules. [Stage 21](../21-first-contact-and-continued-exploration/README.md) established continued-access dominance. No challenger cleared all safeguards. EU and UU failed sham switching and did not establish acceptable sham lifetime loss. Preserve every historical criterion and result. The restricted historical immediate-contact subgroup stays closed, including during validation.

**Primary prediction.** The original crossover amplifies the discrimination effect of continued permission by more than one percentage point. The working explanation predicts a positive contribution from replacing an instance within family. Additional family specificity and sensitivity to the particular training schedule are competing, potentially coexisting explanations. Estimate both directly. Assess the viability of each intervention separately. Late correction cannot erase an earlier false switch or death.

## Experiment

Use only EE and EU. E permits redirects at offsets 0, 9, 18, 27 and 36 after the silent boundary b. Both rules use E through the first completed observation at the physical alternative in offsets 0–47, inclusive. EE keeps E. EU allows every later in-window request starting at the next decision. Neither rule forces a redirect. The E clock never restarts. From +48 through the end, all surviving copies have unrestricted permission and retain their assigned controller.

The old marker keeps its physical acquisition identity in both worlds. A completed visit to the opposite marker counts by either route, including a leave or fatal settlement. A debit that kills before observation supplies no contact. Pre-boundary visits cannot trigger the gate. Encode absence as −1 and immediate contact as 0. Keep the trigger private to each world and controller. Within a given history and controller, EE and EU must share the entire triggering update. Across controllers, even the first contact can differ.

At b, retain the complete prefix built by A or H. Cross it with the four incoming controllers below. The first letter of a cell names the builder. A prime belongs only to the incoming table.

| Prefix | 0 · Continue | 1 · Original cross-family | 2 · Independent same-family | 3 · Independent cross-family |
|---|---|---|---|---|
| A | AA | AH | AA′ | AH′ |
| H | HH | HA | HH′ | HA′ |

Each incoming table acts from b, **before** contact can occur. All copies inherit the same ordinary learner, exposure counts, recent buffer, reserve, remaining tokens and physical clock for a given prefix. A different incoming policy can change which histories qualify for continued permission. This experiment estimates the total interaction of two external decisions. It cannot isolate a causal effect per repeated encounter, a handoff specifically at contact, or an agent's own selection of a controller.

### Unchanged architecture and required routing

Restore all four epoch-256 tables per panel from the [frozen bundle](../20-temporal-organization/frozen-input/members.csv) against the [Stage 18 manifest](../18-policy-handoff/data-SHA256SUMS) and [Stage 21 provenance](../21-first-contact-and-continued-exploration/results/provenance.txt). The original pair shares one practice schedule. The primed pair shares an independent practice schedule with the same training budget. These are two matched training instances per family. No new training or retraining is permitted.

| Controller | Archive label | Table index | Reader index | Exposure bit for the site opposite the current ordinary proposal |
|---|---|---:|---:|---|
| A | A | 0 | 0 | At least eight cumulative observations, including acquisition |
| H | H | 1 | 1 | At least one visit among the last eleven completed challenge observations |
| A′ | Ap | 2 | 0 | Same cumulative rule as A |
| H′ | Hp | 3 | 1 | Same recent rule as H |

In the [existing lookup](../../src/probing/discovery/revisit/pulse/viability/trajectory/attribution/maintenance/handoff.rs), the reader takes a binary builder index and a relative arm. For builder x and opposite family y, the ordered (table, reader) pairs are (x,x), (y,y), (x+2,x), (y+2,y). Passing the table index as the history index would silently give A′ the recent reader. Use the full inherited history. No restricted-history diagnostic, hybrid, delayed handoff or donor state enters a decision.

Keep 144 states, two actions and 288 values per frozen table. The [row index](../../src/probing/discovery/revisit/pulse/viability/trajectory.rs) combines four reserve bands, two prices, the exposure bit, three comparative-return codes and three token bands. The [return comparison](../../src/probing/discovery/revisit/pulse/viability/trajectory/attribution.rs) uses the preceding twelve completed events. It stays neutral during warm-up, above the deterioration cutoff, without both routes, or on equal net returns. Otherwise compare redirected returns after price with ordinary returns. The eleven-observation exposure window and twelve-event return history remain distinct.

A feasible request requires tokens and a strictly larger redirect value. Row support is recorded separately. A tie follows the ordinary proposal. Compute the proposal, row and recommendation before applying permission. A blocked request preserves the ordinary marker and command. A redirect targets the opposite **proposed** marker and uses the indexed destination command. It may return to the old site. Keep the base debit of 2, clipped surcharge, 256 reserve cap, settlement, learning on completed feedback and the existing stay/leave rule. Charge a token even for a fatal redirect. The evaluator alone knows the boundary, world label, physical target, gate and future draws. No new input, reward, learned capacity or autonomous selection.

### Proposed scale and pairing

Retain 128 historical training panels. Propose 256 fresh evaluation roots per panel, balanced 64 per physical old-marker × polarity cell. Reserve disjoint evaluation, assignment, validation and benchmark namespaces only after approval. Pre-index all scenes, noise, commands, ties and other physical draws by root and bout. Each root supplies 512 acquisition bouts, b in 1–256, four reserve × price conditions (64 or 192 × 0 or 4), 64 nonrenewable challenge tokens, and unrestricted A and H prefixes. In reversal the mapping changes at b. In sham it stays fixed. Challenge length is 4,096 attempted bouts at most, including the fatal attempt.

| Unit | Proposed count |
|---|---:|
| Fresh roots | 32,768 |
| Matched root/resource sets, each with both prefixes | 131,072 |
| Assigned reversal–sham pairs per builder × incoming controller × permission | 131,072 |
| Assigned pairs per relative arm × permission, both builders | 262,144 |
| World continuations across all cells | 4,194,304 |
| EE/EU trajectory checks within controller and world | 2,097,152 |
| Nominal intervention positions including unavailable positions | 201,326,592 |

Each panel contributes 1,024 assignments per cell. Pair all cells within root/resource set before averaging. Give both builders equal weight. Include prefix deaths, absent contact, zero tokens, ties, missing opportunities, all fatal attempts and all collapses. A corrupt or missing record invalidates verification. It cannot become a zero score. No substitutions, interim looks or sample expansion.

## Endpoint and exact decomposition

At b and +48, use the inherited read-only 32-scene ordinary preference assay before the current pulse. Strict old means 0–15 alternative choices, tie 16, strict alternative 17–32 and death −1. A world earns one switch for strict old at entry, completed alternative feedback during the window and strict alternative at +48. All other assignments earn zero. Score each world independently even if its twin dies. For secondary switch counts at +12, +36, +256 and end retain the same entry criterion and count visits since b up to that assessment, including visits after the gate closes. Assess the end state after the final attempt.

Let R and S be assigned reversal and sham switch percentages. Primary discrimination is D = R − S. Also report responsiveness (R + S)/2, signed recognition requiring a surviving strict-old opposite twin, and Q, the share of switches in reversal at balanced prevalence. Q depends on prevalence. Recompute ratios from counts in every draw and report undefined support. Keep Q outside the linear accounting.

For any linear outcome, let d(XY) be EU minus EE in cell XY. For each builder X with opposite family Y, write d0, d1, d2, d3 in relative arm order. Compute each contrast directly from the indicated cells.

| Effect | Within builder | Equal-weight expression |
|---|---|---|
| **I** · Original crossover amplification | d1 − d0 | [(d(AH) − d(AA)) + (d(HA) − d(HH))] / 2 |
| **G** · Independent replacement within family | d2 − d0 | [(d(AA′) − d(AA)) + (d(HH′) − d(HH))] / 2 |
| **F** · Additional family change among independent replacements | d3 − d2 | [(d(AH′) − d(AA′)) + (d(HA′) − d(HH′))] / 2 |
| **L** · Original minus independent instance within the incoming cross-family controller | d1 − d3 | [(d(AH) − d(AH′)) + (d(HA) − d(HA′))] / 2 |
| **K** · Independent cross-family amplification | d3 − d0 | [(d(AH′) − d(AA)) + (d(HA′) − d(HH))] / 2 |

**Require exact reconciliation I = G + F + L, K = G + F and I − K = L.** Estimate L and its paired interval directly from the original and primed cross-family cells. Check the identities on integer contributions per matched set, builder, panel, pooled sample and bootstrap draw, including A-built minus H-built differences. Clear factors of two and the common lifetime denominator before comparing. Also compute each interaction as the corresponding replacement contrast in EU minus that in EE. Stop on any discrepancy. Interval endpoints need not add.

The [EP-01 proof](../../formal/Proofs.lean) establishes integer cancellation. Its three identities give two independent equations. The [independent audit](../../docs/ep-01-independent-audit.md) found that exchanging G and L escaped the pilot's synthetic behavioral checks because their values coincided. Require direct signed comparisons to the independently specified coefficients and mixed examples before relying on any identity. Executable verification covers the particular records checked. Scientific conclusions additionally require the assigned population, approved analysis and safeguards.

L holds the incoming family and exposure rule fixed while changing its trained table. It captures sensitivity to these practice instances, including schedule sharing with the builder. It cannot identify training variance in general. G changes the instance within the builder's family. F compares two replacements trained on the same second schedule. Different levels of behavioral disruption can still accompany F.

### History and fixed-controller views

Publish each of I, G, F, L and K by builder, its equal-weight mean and its paired A-built minus H-built difference. Retain the eight underlying d values and all sixteen levels. For each permission separately and for d, report H minus A and H′ minus A′ on **both** histories with the same sign convention, their equal-weight means and direct history differences.

For d, fixed H minus A equals I_A on A-built histories and −I_H on H-built histories. Its mean is (I_A − I_H)/2 and its history interaction is 2I. The primed equivalents use F_A, −F_H, (F_A − F_H)/2 and 2F. These are alternative expressions of the same evidence. A positive average H′ advantage can coexist with little history dependence. Also report original minus primed **for each fixed family** on both builders. For A these are −G_A and L_H, for H they are L_A and −G_H. Report direct paired means and differences. Preserve physical direction, polarity, resource and boundary strata separately as exploratory estimates.

## Prospective decision rules

All margins are absolute percentage points. Use unrounded simultaneous bounds and strict inequalities. An endpoint touching a threshold fails that criterion. Publish the full decision record even when an earlier claim fails.

### Independent flags

For an interval with lower bound lo, upper bound hi and applicable practical margin m, record separate fields. Each field uses its own test. A missing required bound blocks verification. A comparison with no registered margin for a particular field is marked inapplicable.

| Field | Rule |
|---|---|
| Directionally positive or negative | Positive if lo > 0. Negative if hi < 0. Otherwise neither direction is established. |
| Practical superiority or deterioration | Superior if lo > m. Deterioration if hi < −m. Otherwise neither is established. |
| Practical equivalence | lo > −m and hi < m. If neither practical direction nor equivalence holds, practical magnitude remains unresolved. |
| Safeguard outcomes | One pass flag per applicable R, S, survival and lifetime check. Keep their conjunction, first missed criterion and the separate final claim decision. |

**Synthetic decision examples.** At m = 0.5, [+0.10, +0.30] is directionally positive and practically equivalent. [+0.10, +0.50] is directionally positive with unresolved practical magnitude. Neither is practically superior. These examples add no hypothesis tests. Record adverse threshold crossings independently. For an upper ceiling, harm beyond the ceiling requires lo above it. For a lower floor, harm beyond the floor requires hi below it. An inconclusive safeguard still withholds the safeguarded claim.

### Interpretation order

1. **Replication.** Require the lower bound for pooled I on D above +1 and both builder-specific lower bounds above zero for a replicated positive crossover in both histories. Report a pooled result separately if either builder fails. Use ±1 for practical equivalence of pooled I and K. A one-point gain corresponds to ten additional net switches per 1,000 assignments.
2. **Attribution.** Use ±0.5 for pooled G, F and L, all ten builder-specific effects and all five A-built minus H-built differences. This sets the minimum contribution of interest at half the primary target. A failed superiority test gives no equivalence claim. A fixed-controller interval obtained by sign reversal or rescaling inherits the transformed margin and bounds. For example, the fixed H′ minus A′ history interaction 2F uses ±1.
3. **Interpret the pattern.** Practical superiority of G supports amplification from changing instances within family. Practical superiority of F supports an additional family contribution. A material L indicates sensitivity to the trained instance, with positive values favoring the original cross-family table. Effects can coexist or cancel. For a predominantly generic explanation require replication, G above +0.5, K above +1 and both F and L equivalent within ±0.5. To extend that explanation to both builders require G above +0.5 in each and F and L equivalent within each builder. Claim similar effects across builders only when the direct history difference clears equivalence. If replication fails, report the protected components individually and withhold an explanation of a replicated crossover.
4. **Separate amplification from useful performance.** A positive interaction can arise because the comparator deteriorates. Require the applicable direct comparisons below before making a safeguarded improvement claim. Even large interaction estimates cannot compensate for a missed sham or viability criterion.

**Limit on the generic explanation.** “Predominantly generic” names the prespecified pattern of contrasts only. Separate equivalence of F and L within ±0.5 does not establish that G accounts for a majority of I. They can add in the same direction. For example, the illustrative values G = 0.60, F = 0.45 and L = 0.45 give K = 1.05 and I = 1.50. Even arbitrarily narrow intervals around those values could clear the pooled pattern while G is only 40% of I. A majority claim for positive I would require separate evidence that 2G − I > 0. No such test, share estimate or causal attribution is authorized. The 202 protected intervals and original criteria are unchanged.

### Safeguards and comparators

Write E0–E3 for EE under relative arms 0–3 and U0–U3 for EU. The shorthand U here changes only post-contact access. All comparisons below pool builders equally.

| Question | Direct differences, challenger minus comparator |
|---|---|
| Does continued permission help this incoming controller? | U0 − E0, U1 − E1, U2 − E2, U3 − E3 |
| Does the replacement help under continued permission? | U1 − U0, U2 − U0, U3 − U2, U1 − U3, U3 − U0, in I, G, F, L, K order |
| Does the combined intervention help relative to uninterrupted even access? | U1 − E0, U2 − E0, U3 − E0 |

For each of these twelve contrasts require, in order, D lower bound above +1, R lower bound above zero, S upper bound below +1, then survival lower bounds above −2 in **each** world at +48, +256 and challenge end, then lifetime lower bounds above −2 in each world. At each step check reversal before sham. Lifetime is 100 × attempted challenge bouts / 4,096. Two points equal 81.92 bouts. Report first missed criterion, all subsequent estimates and any demonstrated harm. Failure to exclude excess harm differs from an interval entirely beyond the harm margin.

For each pooled amplification I, G, F, L and K apply its own D rule above and the same ten component checks directly to the interaction in R, S, six survival rates and two lifetimes. This measures differential cost. Reserve **safeguarded amplification** for an interaction clearing its registered D criterion and those checks **and** passing direct comparisons for the challenger under continued versus restricted permission, against its named EU comparator, and against E0. For example, F requires U3 − E3, U3 − U2 and U3 − E0. A negative L remains interpretable without a post hoc reversal of the challenger. Print direct and interaction decisions separately. No favorable subgroup, late recovery or energy measure can rescue a failure.

For replication the two builder checks use directional positivity, even when the builder effects do not individually exceed +0.5. Record pooled practical superiority, replication across builders, component safeguards and direct comparisons separately. For the twelve direct D contrasts the improvement flag uses +1. Do not infer a new equivalence or safety criterion for an outcome with only a one-sided requirement. All flags reuse the existing protected intervals.

### Paired inference and multiplicity

One prespecified family controls the two-sided familywise error target of 5% under the paired bootstrap approximation.

| Protected estimates | Count |
|---|---:|
| D for I, G, F, L, K, each pooled, A-built, H-built and A-built minus H-built | 20 |
| R, S, six survival and two lifetime interactions for each of those five pooled contrasts | 50 |
| D and the same ten outcomes for each of the twelve direct contrasts | 132 |
| **Total** | **202** |

Use **1,010,000** common draws of 128 whole training panels with replacement via the inherited Rust PCG64 sampler, seed **222022**. Retain all assignments, cells, worlds, horizons and controller pairings in each selected panel. Calculate the actual paired contrast in each draw. Use linearly interpolated percentiles at 1/8,080 and 8,079/8,080 for Bonferroni bounds, giving approximately 125 draws per tail. The larger draw count controls numerical resolution in the tails, without adding experimental units. Store the common draw digest. Use exact sign/scale transformations of protected intervals for algebraic aliases. No additional test or independent corroboration arises from an alias.

Also report pointwise 95% intervals. All comparisons outside this family, including additional fixed-instance summaries, conditional recovery, phase-specific mortality, behavioral diagnostics and costs, are exploratory. Recompute conditional numerators and supports together, give missing draws and omit an interval if observed support is zero or any draw is undefined. No change of margin, endpoints, sample size or family after inspection. A wide interval is an admissible outcome, particularly for equivalence with only 128 panels. Generalization concerns fresh evaluation worlds for these frozen panels.

## Mortality, contact and preference trajectories

Retain one linked record per panel, root, resource, builder, incoming table, permission and world. Record attempted challenge bout of death, cause (fatal debit or fatal settlement), reserve, tokens and completed feedback. Death is absorbing. Record survival through bout 4,096 separately from a fatal final attempt. Keep two contact times, the gate trigger in offsets 0–47 and first physical alternative feedback since b through challenge end. A later first contact never activates the gate.

### Death ledger

Classify each death exactly once by the contact history of that copy at death and by the assessment interval in which it occurs.

| Contact phase | Assignment rule |
|---|---|
| Prefix | Death before b, including any pre-boundary visits |
| Before first feedback | No completed post-boundary alternative observation by death, including a fatal debit aimed at that site |
| On first feedback | The first completed alternative observation is followed by fatal settlement on that bout |
| After first feedback | A later attempt kills the agent, including a fatal debit or a fatal repeat |

Cross the rows with prefix, [0,12), [12,36), [36,48), [48,256) and [256, end] in decision offsets from b. The last interval includes the final attempted bout. Retain separate flags for first contact within the gate, only after it closes, or never. Within the window, deaths on contact belong to the initial rule. Distinguish deaths after contact before +48 from later deaths under common unrestricted access. Classify deaths after +48 even in copies with no trigger. A fatal debit adds no observation. Record first contact at offset zero separately from absence for accounting only.

At b, +12, +36, +48, +256 and end publish alive, incident deaths since the preceding assessment, cumulative deaths and their phase × cause breakdown by world and cell. Use all assigned lives as the primary denominator. Verify alive plus cumulative deaths equals assigned, and each fall in survival equals the intervening deaths. Reconcile each survival contrast to the negative sum of cumulative death contrasts, including I, G, F, L and K. A prefix death is carried forward exactly once per assigned copy. For EE versus EU within a controller, prefix and in-window pre-contact or triggering deaths must agree exactly. Mortality strata are outcomes of intervention and cannot establish mediation.

### Recovery and realized experience

Report full assigned transitions at +48 → +256, +256 → end and +48 → end, plus linked three-checkpoint paths. Use strict old, tie, strict alternative and dead as mutually exclusive assay states. Keep initial preference and qualifying switch flags separately. Reconcile all marginals. In sham follow the +48 false switches individually. At each later checkpoint separate alive strict-old correction, alive strict-alternative persistence, tie and death. Identify correction followed by death or renewed false preference, and later qualifying false switches outside the original cohort. In reversal report analogous retention or loss of the appropriate preference. A missing live assay is an error.

Report every joint count per assigned life before giving selected-cohort fractions and exact supports. Zero later switches does not establish universal recovery. Checkpoints cannot establish exact correction times or unobserved changes between assays. Survivor and false-switch cohorts can differ across arms. Interpret their rates descriptively.

Separate planned, dead, empty-budget, declined, accepted and blocked opportunities. Report first contact, immediate survival, later live decision, tokens, remaining slots, next debit affordability, second contact, repeats by physical site and route, and ordinary feedback after exhaustion. Include actual base and surcharge debits, settlement, reserve change and token expenditure through contact, afterward through +48 and over follow-up. Ordinary exploration remains possible after token exhaustion. Use a read-only comparison on shared boundary states to record raw and feasible recommendation disagreements, direction, ties, support and budget across the four readers. Do not weight outcomes by realized disagreement or exposure.

## Validation protocol after written approval

### 1. Independent assignment reconstruction

The observer is an evaluator-only Rust verification path. It may consume the approved specification, sealed inputs, immutable indexed scenes and physical event records. It must derive expectations independently of the producer's assignment enumeration, controller selector, history projection, row index, decision, endpoint, contrast and aggregation helpers. Producer labels and values are observations to compare. No check supplies feedback, changes the schedule, advances a shared random stream or adds agent state.

**Reconstruct the expected population before reading outcomes.** After authorization and sealing, enumerate the expected keys from the approved allocation and independently reconstruct physical old marker, polarity, boundary and indexed stream identities. Bind every receipt to the allocation and input digests. Reject unknown labels, invalid ranges, omitted or extra keys and duplicate keys. Equal row counts alone cannot establish identity.

| Record | Independent identity and check |
|---|---|
| Prefix | Panel, evaluation root, initial reserve, price and builder. Attach acquisition evidence and the complete pre-boundary state or prefix death. |
| World continuation | Prefix key plus relative arm 0–3, EE or EU and reversal or sham. Derive the named controller, table digest and history reader from the two mapping tables above. Require exactly 16 continuations per prefix. |
| Physical step | Prefix or continuation key plus absolute challenge bout. Derive the offset from b. Bind the indexed scene, proposal, executed marker and command, feedback availability, pulse, payout, stay, costs, reserve, tokens and death. |
| Assessment | Continuation key plus checkpoint. Link to the verified event sequence, cumulative physical visits, live status and ordinary preference. Never infer an absent observation from a missing row. |
| Contribution | Pair only records differing in world for R − S, then records differing in permission for EU − EE. Compare arms only within the same prefix. Match builders on the original panel/root/resource key. |

Verify both worlds share the intended prefix, exogenous draws and physical identity. Check the actual contingency against the assigned world at the silent boundary. Derive the target from acquisition. Reconstruct the switch and both contact clocks from physical observations and assays. Bind each signed contribution to the underlying keys and their verified lookup and event receipts. Require exactly one source record per expected key before resampling. An unavailable biological opportunity still has an assigned record. A complete prefix death supplies terminal records for every continuation.

### 2. Provenance, semantics and off-sample checks

- Verify raw and compressed digests, panel and epoch, four unique labels, every state 0–143 exactly once per table, finite action values and exact action counts. Compare frozen bytes before and after evaluation. Validate matched original and independent practice schedules and disjoint future evaluation namespaces. Check old-marker and polarity balance and indexed randomness.
- Independently derive each of the eight builder × incoming mappings from the named matrix, without calling the engine's reader selector. Check the actual table label and reader index **before** checking the row and recommended action. Require agreement on every live lookup, including blocked requests, ties, unsupported rows and exhausted tokens. Record coverage by builder, label, reader and row. Inactive copies receive unavailable lookups.
- Use a separate observation ledger to reconstruct cumulative visits, the preceding eleven physical observations and the twelve-event net-return comparison. Test cumulative 7/8, recent ages 11/12, warm-up 11/12 and eviction at 13, net change at −12 and on either side, missing routes, equal returns, both prices, reserve boundaries 32/64/128 and token boundaries 0/1/16/17. Include leaves, a proposal already targeting the physical alternative, and histories in which the two bits differ in each direction. Verify the row, two values, support counts, feasible request, permission and executed command separately.
- On identical snapshots A and A′ must address the same row, as must H and H′. Different tables can recommend different actions. When the two exposure bits coincide all four readers must address the same row. Require deliberately swapped table labels, a wrong reader for A′ and a mismatched exposure bit to fail the verifier even when recommendations coincide. Test preservation of history across handoff and unchanged frozen preference on identical evidence.
- Compare original cells against [Stage 21](../21-first-contact-and-continued-exploration/DESIGN.md) on identical off-sample inputs. Check all four incoming lookups against [Stage 18](../18-policy-handoff/DESIGN.md) at identical states. Exercise b = 1 and 256, both worlds and physical directions, reordered branches, diagnostics on/off, depleted prefixes, leave, fatal debit, fatal settlement, expiry of tokens and contact at offsets 0, 9, 36, 46, 47 and 48 or never. Test exact deaths immediately before and at assessment boundaries, correction followed by death, ties and newly appearing false preferences.

Run every applicable [EP-01 synthetic arithmetic and mutation control](../../docs/ep-01-verification-v0.2.md#mutation-requirements) before collection, including all pairwise formula exchanges, both global subtraction reversals, common scaling, denominator errors, missing collapses, duplicate and substituted assignments, wrong twins and bootstrap multiplicity changes. Require baseline acceptance, preserved unrelated invariants and the intended rejection for each defect. A checksum failure alone is insufficient. Keep synthetic cases out of all study numerators, denominators and bootstrap panels.

### 3. Complete independent online verification

**Coverage includes every live timing lookup.** Verify unrestricted builder prefixes once per physical prefix, then each incoming continuation from b through death or bout 4,096, including after +48. Verify acquisition as the source of ordinary evidence and cumulative counts. Keep diagnostic boundary recommendations separate from executed decisions. Trace sampling cannot reduce online coverage.

1. Independently load the frozen table bodies from validated sources. Bind each actual selected table to its panel, epoch, label, index and immutable content digest. Compare the selected object and reader at the point of use. A self-reported name or action is insufficient. Reject out-of-domain indices before any fallback can select a reader.
2. Reconstruct the ordinary evidence, proposal and tie choice from acquisition and prior physical feedback. Maintain a separate event history with cumulative visits, recent physical markers, return components, actual reserve changes, remaining tokens and prior attempts. Acquisition contributes to cumulative counts. Recent challenge history starts empty and persists through b. Fork the observer's own prefix state alongside the assigned copies.
3. Before each effective action independently derive the exposure bit for the site opposite the proposal, comparative-return code, row, both action values and support counts, raw preference, feasible request, permission and permitted action. Compare the actual table and reader first, then the inputs and row, then the recommendation and execution. Include ties, declines, blocked requests, exhaustion and fatal attempts. Check the gate against the physical alternative independently of the proposal.
4. Verify the destination command, debit, feedback or its absence, learning, settlement and death against the indexed physical event. Advance the observer only from verified events. Reconstruct every assay from the observer's evidence and frozen bank. Compare the signed contribution before aggregation. Validation must be behaviorally inert on identical off-sample inputs.

**Independent coverage receipts.** Derive the expected ordered live keys from the physical clock, entry state, attempted lifetime and death ledger independently of lookup callbacks. For each prefix count its attempted pre-boundary bouts once. For each continuation require its total attempted bouts minus its prefix attempts. Count the fatal attempt. After death count unavailable nominal positions separately and require zero live lookups. Reconcile expected, emitted, independently checked and matched key sets exactly, including order within a trajectory. Equal totals or matching digests alone cannot replace this comparison.

Record revision and input identities, panel, phase, builder, controller, reader, permission, world, row coverage, counts of expected, emitted, checked, matched, unavailable, missing, duplicate, unexpected and mismatched events, and digests of ordered keyed observations and checks. Use separate prefix and diagnostic records where dimensions do not apply. Link each continuation to the verified prefix and retain its own counts, digests and assessment keys. Aggregate receipts to panels and the full assignment. Require zero errors and a complete receipt for every panel. Preserve the first failure with its key, step, expected and actual fields, last verified state and affected outputs. A stopped or incomplete check cannot receive a pass.

### 4. Exact trajectories and accounting

Verify inherited state across all incoming copies at b. For each of the 2,097,152 EE/EU pairs compare state and events field by field in lockstep through the triggering update and until the first differing effective action. Cover indexed draws, ordinary counts and commands, timing inputs, table and reader, lookup, recommendation, physical action, debit, pulse, decision, settlement, buffers, tokens, reserve, clock, death and all assays. Permission may differ after the trigger. The first physical difference must be an otherwise feasible redirect allowed by EU and blocked by EE strictly after contact and before +48. Verify equal pre-action states at that decision. Thereafter continue independent online verification of each copy. Later coincident actions cannot reestablish common history.

Require complete physical identity through death or the horizon for absent in-window contact, contact at 47, fatal triggering settlement, zero tokens after contact (including the last token spent on contact), and any pair without effective divergence in the window. A contact at zero permits the first difference at offset one. No equality across different incoming policies is presumed beyond shared initial state and common effective actions. Verify all 48 nominal positions including those after death. Compare within world, without using the opposite twin's outcomes.

### 5. Sampled offline reconstruction and full archive checks

Freeze sample membership from the independently derived root list before outcomes. Select the lowest root per physical old-marker direction in each panel, giving 256 roots, with all resources, builders, controllers, permissions and worlds. Preserve the complete acquisition, prefix, decision, physical feedback and lookup traces for this sample, including terminal cases. Never replace an unavailable trajectory. A separate offline Rust reader must rebuild sample membership, states, table and reader selection, inputs, actions, contact, assays, death and contributions from the frozen inputs and physical evidence without using producer or online-verifier decisions as expectations. Compare both paths and the corresponding coverage receipts exactly.

Publish separate coverage statements for full online verification, sampled offline lookup reconstruction and full offline assignment and outcome accounting. The sample does not establish full offline lookup coverage. Treat claims about mortality partitions and selector behavior as finite checks on these records. Any new universal guarantee requires its own reviewed statement and proof.

- Retain assignment and life ledgers, both contact clocks, first divergence, identity coverage, phase accounts, physical visit times and routes, assays, death classifications, coverage receipts and paired integer panel contributions. Check decompressed bytes against raw digests for every shard.
- For every assigned life, the offline reader must reconstruct switches, contact, survival, capacity, preference paths, death phases and lifetime from underlying observations and records. Verify all cell sizes, equal weights, ties, opposite-world deaths and zeros. Reconcile the full death ledger, late switch entrants and selected cohort paths to assigned totals.

### 6. Independent arithmetic, resampling and decisions

- Verify the [four signed basis vectors and mixed cases](../../docs/ep-01-verification-v0.2.md#synthetic-expectations-for-review) against the actual computation and export path. Independently construct the signed coefficient matrix and reconstruct the two upstream subtraction directions from named records. Verify raw numerators, positive denominators, weights and units independently before any division. Use checked integer products, sums and differences, clearing common factors exactly.
- For assigned switch percentages use 100 times the signed count over N. N is 1,024 per builder and cell within a panel and 131,072 across panels. On equal supports divide the sum of the two builder counts by 2N and their signed difference by N, with the same percentage factor. Divide attempted bouts by a further 4,096 for lifetime and the sum of world switch rates by two for responsiveness. Never use surviving lives or realized contacts as the assigned denominator. Reconstruct Q from its own switch support outside the linear identities.
- Independently regenerate the ordered panel draws from the frozen sampler specification. For each draw verify all 128 indices in order, every panel's multiplicity including zeros and repeats, and total multiplicity 128. Match the actual weight applied to each panel for every arm, builder, endpoint, horizon and contrast. Check integer weighted totals, support, identities and the ordered draw digest. Draw multiplicities are the only permitted repetitions of assigned contributions. Equal draw sizes or a common but incorrect draw stream cannot suffice.
- Reproduce the 202 protected estimates, both sets of bounds, decision flags, composite decisions and first failed safeguards from integer panels. Test zero effects, isolated G, F or L, cancellation, opposite signs across histories, fixed-controller sign reversal, exact boundary equality, simultaneous directional positivity and equivalence, zero support and a favorable interaction with a harmful direct effect. Require exact integer agreement and numerical agreement within 1e−10 points for interpolated intervals, with identical flags using unrounded values.
- Stop on any mismatch before interpretation. Retain evidence and investigate without replacing assignments. Preserve historical records. Use pure Rust and fresh external directories for all later executable work. Benchmark a disjoint panel before collection. The [Stage 21 resource record](../21-first-contact-and-continued-exploration/ALLOCATION.md) provides a baseline of 6.14 GB raw and 0.80 GB compressed at the same continuation count. Measure added lookup, mortality and resampling costs, bound memory by processing contrasts in batches, and verify space for raw, packed, verification and recovery copies before proceeding.

## Decisions requested for written approval

1. Two original builders, four frozen incoming tables, EE and EU, fresh paired worlds, the proposed scale and unchanged 144-state architecture.
2. Primary I, direct G, F, L and K, exact reconciliation, history-specific and fixed-controller reporting and the stated practical margins.
3. The unchanged 202-interval family, separate directional, practical, equivalence and safeguard flags, and distinct amplification and direct benefit decisions.
4. Linked mortality and recovery accounting, keyed reconstruction, complete online checks, sampled offline verification, coverage and mutation receipts under the separately gated study section of EP-01 v0.2, and all historical restrictions.

**Status remains proposed.** No Stage 22 implementation, allocation, fixtures, benchmarking, collection or publication is authorized by this draft.
