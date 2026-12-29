# Stage 21 · First Contact and Continued Exploration

**Prospective design v0.1 · Approved**

Does the discrimination advantage of unrestricted exploration arise mainly from permission to redirect **through the first completed encounter with the physical alternative**, or from permission **after that encounter**? Can either change improve recognition relative to even access while preserving sham performance and viability?

The design commit fixes the proposed hypotheses, margins, comparison family and interpretation below for review. Written approval and any amendments must be recorded here before implementation, fixtures, seed allocation, benchmarking or collection. Preserve the reviewed version in Git. Freeze the approved version before inspecting retrospective subgroup outcomes. The historical immediate-contact subgroup is outside this protocol. Any later analysis of it requires separate authorization and an exploratory label. Its outcomes cannot select the prospective comparisons, thresholds, population or analysis.

## Motivation and scope

Stage 20 found small differences between three five-offer schedules. Its descriptive unrestricted comparison showed greater reversal–sham discrimination alongside more sham switching and shorter mean sham lifetime. Extra contacts were largely repetitions. A count of repeated contacts cannot tell how much an earlier permission decision contributed to subsequent behavior. Stage 18's failed sham safeguard and Stage 19's exploratory status still apply. [Stage 20 report](../20-temporal-organization/README.md) · [Stage 19 clarifications](../19-responsiveness-and-discrimination/CLARIFICATIONS.md) · [Stage 18 decision order](../18-policy-handoff/README.md)

**Primary prediction.** Increasing permission after contact will have a larger average effect on assigned discrimination than increasing permission through contact. A reverse result, a practically small difference and unresolved uncertainty are explicit alternatives. Test the total unrestricted effect afresh. Evaluate each change against EE separately, including both safeguards and any deterioration. Allow the two permissions to interact.

The unit of intervention is a rule for authorizing the frozen controller's requests. Before-contact permission can change contact timing, command, cost, survival and the history inherited at contact. Later permission can change ordinary behavior, returns to either site, continued observation and survival. The estimands are total effects of these rules in the simulator. They cannot identify the causal value of a particular observation, the fraction of improvement mediated by repetitions, or an agent's autonomous discovery of when to explore.

## Intervention

Let b be the silent boundary and t the decision offset from b, starting at zero. E allows a requested redirect at offsets **0, 9, 18, 27, 36**. U allows it at **every offset 0–47**. The first letter governs decisions through the trigger, inclusive. The second governs subsequent decisions in the same window.

| Arm | Until and including contact | After contact | Purpose |
|---|---|---|---|
| EE | E | E | Stage 20 even reference |
| UE | U | E | Open initial access only |
| EU | E | U | Open continued access only |
| UU | U | U | Stage 20 unrestricted reference |

Define the old marker by its physical acquisition identity. The alternative is the opposite physical marker throughout reversal and sham. It may differ from the marker opposite the current ordinary proposal. Each world and arm has its own trigger time τ, the earliest offset 0–47 with **completed feedback at that physical alternative**. Pre-boundary observations never trigger the gate. The first encounter can be ordinary or redirected. A leave counts. A fatal debit supplies no observation. An observed encounter followed by fatal settlement counts and has no live successor. An attempt, request, offer or old-marker visit alone cannot trigger the change.

1. At each live decision, compute the ordinary proposal and command and the feasible frozen timing recommendation from the current history. Use only feedback already completed to select the active permission. Apply the ordinary proposal and its command on decline, tie, empty budget or blocked redirect. A permitted feasible redirect uses the inherited command indexed by bout and destination. Ordinary movements to either site remain possible throughout.
2. Execute the inherited debit, feedback, learning and settlement sequence. A redirect consumes a token even on fatal debit. Use base cost 2, the posted surcharge 0 or 4, and the inherited clipped debit and settlement with reserve capped at 256. The evaluator records first contact after execution. The earliest possible change of permission is **τ + 1**.
3. Keep offsets anchored to b. Never restart E, replace missed offers, restore resources, reset evidence or extend the window. With no contact by +48 the first rule governs all 48 positions. At +48 assay before the next pulse, then resume unrestricted operation in every surviving copy through death or bout 4,096. A later encounter cannot reopen this intervention.

### Architecture and information boundary

Reuse the original frozen epoch-256 A and H tables from the [Stage 20 bundle](../20-temporal-organization/frozen-input/members.csv). Exclude independent replicas. Keep **144 timing states, two actions and 288 values per table**, the existing update-free timing lookup and the online count-based ordinary learner. A uses at least eight cumulative observations at the site opposite the current proposal, including acquisition. H checks that site in the last eleven completed challenge observations. Both use the same preceding twelve-event return comparison, warm-up and support rules. Keep the same stay/leave rule, assessment bank and tie ordering. [Ordinary learner](../../src/probing.rs) · [Frozen lookup and physical transition](../../src/probing/discovery/revisit/pulse/viability/trajectory/attribution/maintenance/handoff.rs) · [Stage 20 gate](../../src/probing/discovery/revisit/pulse/viability/trajectory/attribution/maintenance/handoff/temporal.rs)

The evaluator alone holds the trigger record, phase, mask, offset and acquisition-relative physical identity. It may suppress a redirect. It cannot modify the proposal, timing row, action values, sensory input, reward, learning update or physical draws. The trigger ignores world label, pulse value, payout, correctness and informativeness. A paired world never supplies its twin's trigger. The intervention uses privileged knowledge of the hidden boundary and alters which actions can succeed. The agent can experience those changes indirectly. Any inference concerns externally regulated access.

## Prospective population and pairing

Use **128 existing training panels**, each with 256 fresh evaluation roots balanced 64 per physical old-marker × polarity cell. After approval, verify historical table hashes and seal disjoint root and assignment-key namespaces against previous evaluation, training, benchmark and fixture allocations. Reserve separate off-sample validation inputs. Generalization concerns fresh worlds for these learned panels.

Each root supplies 512 acquisition bouts, all four initial reserve × price settings (64 or 192 × 0 or 4), 64 nonrenewable tokens at challenge entry and the inherited b in 1–256. Build unrestricted A and H prefixes through the decision before b. At b preserve the complete state, including terminal records. Cross each prefix with both frozen incoming controllers, all four permission rules and both worlds. Change the physical contingency at b only in reversal. Pre-index layouts, bait, noise, shadows, commands and ties by root and bout as in Stage 20.

| Quantity | Assigned count |
|---|---:|
| Fresh roots | 32,768 |
| Root/resource combinations | 131,072 |
| Matched sets after crossing history and incoming controller | 524,288 |
| Reversal–sham pairs per arm | 524,288 |
| Assigned world continuations across four arms | 4,194,304 |

A matched set fixes panel, root, resource setting, builder and incoming controller. Compare all four arms within that set. Average builders and incoming controllers equally. Preserve the four builder/controller cells, physical directions and resource settings for secondary estimates. Each arm has **524,288 assignments per world**. Keep every assignment, including prefix collapse, depleted tokens, absence of contact, ties, fatal attempts and death in either twin. Missing or corrupt archive data are validation failures, never scored as biological collapse.

## Contact, survival, capacity and continued encounters

Report the following separately by world and arm. Give counts and rates per assigned case first. For every conditional rate publish its numerator, actual denominator and missing support. The rows describe overlapping properties. An ordinary repeat can occur even with no redirect tokens.

| Quantity | Operational definition |
|---|---|
| First contact | Any τ in 0–47. Record offset, marker, command, route, feedback, stay/leave, reserve and tokens before debit and after settlement. Count absent contact separately by entry death, later death without contact, and survival without contact. |
| Subsequent survival | Among contacts, record immediate survival after settlement, reach of a later live decision inside the window, survival at +48 and full lifetime. Separate fatal settlement at contact, death after contact, and administrative end of the window. |
| Potential capacity at contact | Record remaining offsets 47−τ, remaining tokens, reserve, price and future E and U slot counts on the original clock. Separately flag positive tokens and whether the next base-plus-surcharge debit would leave positive reserve. A feasible request can still be fatal. |
| Realized access and execution | By phase count planned slots, missed slots after death, live empty-budget slots, available declines, accepted redirects, blocked feasible requests, ordinary attempts, fatal debits, completed observations and fatal settlements. Distinguish surviving to a slot from accepting a redirect. |
| Continued encounters | Count completed alternative feedback strictly after τ through offset 47. Report zero, one and multiple repeats, second-contact latency, gaps, physical site and ordinary versus redirect route. Publish repeats with exhausted tokens and redirects that returned to the old site. |
| Costs and longer follow-up | Split actual base debits, surcharge, settlement, token spending and reserve change through contact and afterward. Report no-contact costs in the initial phase. Separately show +48 bank, full-life charges, attempted bouts including fatal attempts, terminal reserve and cause of death. |

For accounting, partition the 48 nominal positions using observed τ, keeping the first rule throughout if τ is absent. A fatal triggering settlement still assigns subsequent nominal positions to the second rule with no live access. Distinguish unavailable histories from zero observed repeats. Count first contacts plus repeated contacts exactly once. Show cumulative contact by fixed offsets with death before first contact as a competing outcome. Report conditional latency only for observed events.

**Secondary eligibility analysis.** Within each world and a fixed first rule, use the common contact history of EE/EU or UE/UU. Report post-rule effects first among all contacts, then among contacts alive after settlement with τ ≤ 46 and at least one remaining token. This second set has an opportunity for a later request under U. Record affordability separately. Both sets are defined before the second rule acts. Report each world's switching and survival effects with its own support. Avoid subtracting rates from different selected populations as though they were assigned discrimination. Comparisons conditioned on later survival, realized offers, acceptance or repetition are descriptive. Never condition the primary analysis on these events or pool eligible populations across first rules as interchangeable.

## Endpoints and contrasts

**Primary endpoint.** Use the inherited frozen 32-scene ordinary preference assay at b and +48, before the current pulse. A world earns one switch when alive and strictly old at b (0–15 alternative choices), with completed alternative feedback in offsets 0–47 and alive and strictly alternative at +48 (17–32 choices). A tie is 16 and a dead assay is unavailable. All other assigned outcomes earn zero switch credit. Score a surviving world's switch even when its twin dies.

For each rule, R and S are switch percentages in reversal and sham. **D = R − S** is discrimination in percentage points. Use **M = (R + S)/2** for responsiveness, called U in Stage 20, to keep U available for unrestricted permission. Report Q = R/(R + S) as the share of observed switches in reversal at balanced prevalence. Calculate Q from switch totals in each draw. It is undefined without switches and depends on world prevalence. Keep the historical signed score separate, requiring the opposite twin to be alive and strictly old. Show preference counts, ties, unavailable assays, switches, completed feedback and survival at +12, +36, +48, +256 and challenge end.

Let each arm symbol below stand for its D value. Positive contrasts favor expanding permission, except where the row defines a difference of effects. Compute contrasts within matched set before pooling.

| Contrast | Formula | Interpretation |
|---|---|---|
| Initial, continued E | UE − EE | Open access through contact with continued access restricted |
| Initial, continued U | UU − EU | Open access through contact with continued access unrestricted |
| Continued, initial E | EU − EE | Open access after contact with initial access restricted |
| Continued, initial U | UU − UE | Open access after contact with initial access unrestricted |
| B, initial main effect | [(UE − EE) + (UU − EU)] / 2 | Average initial permission effect |
| C, continued main effect | [(EU − EE) + (UU − UE)] / 2 | Average continued permission effect |
| **G, factorial dominance** | **C − B = EU − UE** | Primary comparison of the two phase effects |
| J, interaction | UU − UE − EU + EE | Change in either simple effect when the other permission opens |
| T, total | UU − EE = B + C | Reproduction of the unrestricted advantage |

Report all nine for D and show R, S, M, survival and lifetime alongside them. Show the four simple effects even when J is small. A change in eligibility, remaining time or budget can itself produce an interaction. Avoid interpreting the decomposition as mediation or a percentage allocation of learning.

### Prospective decision rules

Use unrounded simultaneous bounds throughout. All margins are absolute percentage points. A bound equal to a threshold fails the strict criterion. Report every arm and contrast regardless of earlier results.

1. **Factorial dominance.** Continued access dominates on average if the lower bound for G exceeds +0.5. Initial access dominates if its upper bound is below −0.5. An interval strictly inside ±0.5 supports a practically small difference. All other cases are unresolved. The half-point threshold requires a difference of five net switch events per 1,000 assignments, half the benchmark for an arm improvement. Dominance can occur when both effects are harmful.
2. **Improvement relative to EE.** Evaluate UE, EU and UU separately against EE. Require the lower bound for the corresponding D gain to exceed +1. An upper bound below −1 supports practical deterioration, an interval strictly within ±1 supports a practically small change, and remaining cases are unresolved. T must pass this improvement test to claim that the unrestricted discrimination advantage replicated. For a claim that one phase primarily supports that advantage, require replication, dominance in its direction and improvement of that phase's single-opening arm against EE. Otherwise report only the individual results supported.
3. **Improvement with safeguards.** For each challenger that clears the EE improvement criterion, require, in order, the R lower bound above 0, the S upper bound below +1, both +48 survival lower bounds above −2 and both lifetime lower bounds above −2, each relative to EE. Lifetime is 100 × attempted challenge bouts / 4,096, counting the fatal attempt. The lifetime margin is 81.92 bouts. Publish the first missed condition and all later estimates. Only a passing arm earns the safeguarded claim. Report expenditure and token effects alongside it. These safeguards do not establish energy efficiency.
4. **Interaction and responsiveness.** A J interval above +0.5 indicates a practically larger continued effect under initial U, and one below −0.5 indicates a smaller effect. Strict containment within ±0.5 supports a practically small interaction. Otherwise it remains unresolved. If an interaction is material or paired simple effects have opposing signs, qualify dominance as an average and report the dependence on the other permission. For M against EE, use ±1 for a practical increase, decrease or small change, with the same interval logic. M cannot replace the discrimination criterion.

### Paired inference and multiplicity

Use one prespecified family of **30 two-sided intervals** for the pooled decision rules.

| Family members | Count |
|---|---:|
| Nine D contrasts above, counting each formula once | 9 |
| UE, EU and UU against EE for R, S, M, reversal and sham survival at +48, and reversal and sham lifetime | 3 × 7 = 21 |

Generate **100,000** common paired bootstrap draws with PCG64 seed **212021** using the inherited Rust panel sampler. Each draw resamples **128 whole training panels** with replacement, preserving all roots, conditions, builders, controllers, arms and paired worlds within each selected panel. Recompute direct differences in each draw. Use linear percentile interpolation at probabilities **1/1,200 and 1,199/1,200** for two-sided **99.833333…%** intervals, Bonferroni familywise target 5% under the bootstrap approximation. The three D gains against EE are already in the nine. Reuse the same intervals across decisions. No interim analyses, sample expansion or switching between comparison families.

Also report pointwise 95% intervals. All other comparisons, including subgroup effects, conditional encounter analyses, resource expenditure, Q, signed score and later checkpoints, are secondary and exploratory. Resample ratio numerators and denominators together, record undefined draws, and label estimates unavailable when observed support is zero. No conditional comparison can rescue a missed assigned criterion.

## Validation protocol after written approval

### A. Off-sample checks before prospective collection

- Verify the frozen inputs against the Stage 18 manifests and Stage 20 bundle, original row identities, finite values, table dimensions and frozen bytes. Check disjoint allocation namespaces, balance, independently enumerated masks, indexed random streams and branch-order invariance. Test b = 1 and b = 256.
- Compare EE and UU against the existing Stage 20 even and unrestricted continuations on the same off-sample inputs through terminal state. Verify ordinary commands, pre-indexed redirect commands, declines, ties, exhaustion, fees 0 and 4, clipped debit, settlement, learning on leaves and observation before fatal settlement. Exercise both physical directions and a proposal that already names the alternative.
- Exercise absent contact, first contact at 0, 8, 9, 36, 46 and 47, pre-boundary contact, prefix death, fatal debit, fatal settlement, final token, ordinary repeats and redirects away from the target. Confirm that changing evaluator labels or enabling diagnostics cannot alter recommendations at identical states. Check A's threshold at 7/8 visits, H's expiry at ages 11/12 and the comparative return ledger at 12/13.
- Independently verify the contrast matrix, interval quantiles, sign conventions, strict boundary decisions, all-zero differences, pure main effects, opposite effects, interaction-only cases and zero-support ratios. Benchmark off-sample collection, complete trajectory checks, packing and inference on the mounted external drive. Record measured throughput, memory, storage and recovery headroom before committing to the full run. Keep all executable work in Rust.

### B. Exact trajectory agreement for every assigned comparison

Compare **EE with EU** and **UE with UU** separately within each matched set and each world. This yields 2,097,152 required within-world comparisons. Compare complete state and events field by field in lockstep or by independent deterministic replay. No numerical tolerance, sample-only check or terminal digest alone suffices.

- Verify identical inherited state, random indices and draws, proposals and commands, timing inputs, row, recommendation, active permission, executed marker and command, actual debits, feedback or absence, pulse, payout, stay/leave, settlement, reserve, tokens, ordinary count arrays, visit totals, full recent-event buffer, clock, death and every assay reached **through the triggering encounter, including its entire update**. Only administrative identifiers and the inactive future rule may differ. Both copies must report the same first-contact offset and route, or both must report absence.
- **If contact is absent in offsets 0–47 or first occurs at offset 47, require complete trajectory identity through death or bout 4,096**, including all later assays, final scores for that world and terminal resource accounts. This includes a first contact occurring only after the intervention. A prefix death retains identical terminal copies. Contact followed by fatal settlement also leaves identical terminal histories.
- For earlier contact, require equality through every subsequent common effective action. The first physical divergence must be a feasible redirect request allowed in one copy and blocked in the other, strictly after τ and before +48. Different permission flags can coexist with identical physical actions. With no effective divergence in the window, verify identical trajectories through the horizon. If contact occurs at 0, all arms share that first action and feedback within world, then EE must match UE and EU must match UU for the entire life.
- World-specific comparisons exclude statistics that use the opposite twin. Reversal and sham share exogenous draws and pre-boundary history. Their post-boundary feedback, contact time and eligibility may legitimately differ.

### C. Independent archive and statistical checks

1. Archive per-assignment phase ledgers, physical encounter times and routes, trigger snapshots, separate life and assay streams, and complete sampled traces for the lowest root in each physical direction per panel. Retain full-population trajectory check counts, coverage lengths and first mismatch details. Preserve the historical inputs and write new outputs only to a fresh external directory.
2. Independently reconstruct τ from executed physical markers and observation availability. Reconcile first and repeat counts, nominal positions, live offers, decline, blocking, tokens, fees, settlement, death and lifetime. Confirm exact equality of pre-contact histories, survival at the triggering update and capacity at contact across each post-rule comparison. A contact at 47 leaves zero in-window decisions. Empty tokens prohibit redirects and still allow ordinary feedback.
3. Reconstruct switch flags independently from physical visits, assay and life streams. Reconcile denominators, including single surviving twins, across arms, panels and assignment strata. Verify G = C − B = EU − UE, T = B + C and both differences of simple effects for J on assignment and panel totals. Check D = R − S and 2M = R + S. Swapping the phase labels in the contrast matrix must reverse G, exchange B and C, and preserve J and T.
4. Verify every decompressed shard against its raw digest. Archive integer panel contributions, draw digest, conditional support and all adjusted and pointwise estimates. Reproduce the decision table from panel contributions independently. Stop on any disagreement before scientific interpretation. Preserve failed records and investigate without replacing assignments or changing criteria.

## Approved decisions

1. The four permission rules, physical-contact trigger, original clock and unchanged learner architecture.
2. Fresh paired population, full assigned denominators, separate contact, survival, capacity and repeat measures, and limited conditional interpretation.
3. Primary dominance comparison, ±0.5-point dominance and interaction margins, +1-point EE improvement criterion, sham and viability safeguards, and the 30-interval family.
4. Exact trajectory agreement, verification coverage, prospective freeze and separation of any future retrospective subgroup work.

**Written approval recorded before implementation.** The owner approved v0.1 at commit `772537f`, including all four decisions, prospective hypotheses, margins, multiplicity family and validation protocol. Implementation, off-sample validation, benchmarking, prospective collection, independent verification and publication are authorized. The separate retrospective subgroup restriction remains in force.

Record absent first contact distinctly from contact at offset zero. Assert complete physical trajectory identity for the paired post-contact permissions whenever the triggering update leaves zero redirect tokens, including exhaustion on that encounter. Account for every one of the 48 nominal positions per assigned life, including all unavailable positions following death. These requirements clarify validation and preserve the registered estimands.
