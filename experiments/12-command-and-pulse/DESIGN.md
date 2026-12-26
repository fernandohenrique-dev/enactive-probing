# Stage 12 · Does the learner use the probe command to interpret the pulse?

**Approved v1.0 · Written approval recorded before implementation.** The project owner approved the five histories, matched commands, aligned and inverted readings, sampling plan and decision rules below. Implementation and collection are authorized following registration.

Preserve both commands and their observed sampling frequencies, record missing command–pulse combinations, and retain all roots. Require exact active versus command-labelled passive agreement on counts and decisions before interpretation. This is an implementation invariant and cannot by itself establish that personally executing the action is necessary. Retain the ±5 percentage point directional equivalence rule, the 50% action-blind calibration, immutable frozen assessments and M4 as a historical reference only.

Report site selection, pulse interpretation, historical action–pulse pairing, passive exposure and use of the correct command at decision time separately. For inverted readings the issued command remains fixed and only the lookup label changes.

## Why this question follows Stage 11

In [Stage 11](../11-revisiting-alternatives/README.md), both revisit schedules overcame persistence. The surprise-minus-random switch contrast was −0.02 percentage points (95% interval −0.05 to +0.01). With random revisits, the active learner made balanced stay-or-leave decisions at 87.50% after reversal. Exact replay reached 50.21% and the action-blind observer reached 50.00%. Passive observers reproduced almost every site switch.

The earlier assay let each arm choose a site and command. Replay attached feedback to independent commands during learning. The blind observer pooled commands and used a tie draw to issue a live command. An active learner could also have succeeded by repeating a familiar command and following its usual pulse rule. Those differences leave a question open.

**After the same history, at the same site and with the same pulse, does knowing which command produced it allow the learner to change its decision appropriately before the outcome?** Does that ability depend on having experienced correctly paired commands and responses during learning?

Varela, Thompson and Rosch discuss recurrent sensorimotor patterns and perceptually guided action in *The Embodied Mind* (revised edition, Chapter 8, pp. 151–156 and 173). Here the observable distinction is whether the same sensory event guides different actions conditional on the preceding probe. The experiment concerns the use of command information within this learner. It cannot establish subjective agency or biological autonomy.

## Keep the online history simple

Use the [Stage 11 protocol](../11-revisiting-alternatives/DESIGN.md) with **bounded random revisits** as the single donor policy. Both schedules met the earlier discovery criteria. Random timing removes dependence of the schedule on the donor's prediction errors. The narrower scope leaves surprise timing and its possible speed advantage for separate work.

- Start empty and run 512 ordinary self-directed bouts once per root. Fork every learner's full state and the world streams into true reversal and sham. Keep the initial physical marker **old** and its complement **new** throughout. Only true reversal moves control from old to new.
- Run 4,096 bouts per continuation. Redirect one ordinary proposal to the other marker per 64-bout window using a uniform offset and fair command shared across branches. All other actions are greedy with the existing tie rule. Preserve all counts, priors and costs. No reset, switch cue or parameter tuning.
- Keep the same cells 16 and 24, random side, independent fair bait, polarity, shadow command, 1/8 pulse flip, probe cost 2, decision at tick 6 and terminal feedback ±12 at tick 8. Only staying earns the signed outcome. Deliver selected-site feedback even on leaving. Index independent world draws by root, bout and physical site. Hold all exogenous draws aligned across branches. M4 remains a [historical reference](../07-active-probing/README.md).

## Separate learning history from decision-time information

Each observer receives exactly the donor's selected marker, movement and probe costs, pulse, signed terminal outcome, timing and order. Only the donor selects online probes. Hide all environmental labels, unchosen outcomes and future events. Use the Stage 10 count estimator and smoothing throughout. The decision is stay when estimated stay value is strictly positive, otherwise leave.

| History | Command recorded alongside each outcome | Role |
| --- | --- | --- |
| Active | Executed command | Reference history |
| Shuffled labels | Permutation of executed commands within physical marker and phase | Primary learning control, preserving command frequency and exposure |
| Exact yoked replay | Independent fair command before each response | Continuity with Stage 11 |
| Action-blind | Counts pooled across commands | Pulse-only comparison |
| Command-labelled passive copy | Actual donor command | Positive implementation control |

Construct shuffled counts offline from the donor log at each frozen checkpoint, using only the prefix available then. Shuffle acquisition separately once per marker and reuse that exact acquisition permutation in both branches. For continuation rows, shuffle within marker and available branch prefix using an independent stream keyed by root, marker and checkpoint, shared between branches. Use one prespecified Fisher–Yates permutation per stratum. Keep fixed points and strata with a single command. Report changed-label fractions, number of visits per command and fraction of roots with one or both commands missing. This control tests command–outcome alignment conditional on the observed sample path. It cannot isolate the behavioral effect of changing how that path was generated.

The command-labelled passive copy must reproduce the active counts and matched decisions exactly. Both use the same sufficient statistics. A mismatch invalidates the instrument. Agreement shows that a passive recipient with complete command labels can reconstruct the decision rule. It sets the limit on claims about authorship.

## Frozen test on identical encounters

Use checkpoints 0, 64, 128, 256, 512, 1,024, 2,048 and 4,096 after the fork. Checkpoint 0 uses the original channel. At each checkpoint retain the Stage 10 free-choice assay as a descriptive bridge to Stage 11. Run the following separate matched test on immutable copies. No assessment updates history, consumes an online probe or advances training streams.

1. Use the 32 Stage 10 scenes crossing four layouts (4,12), (11,19), (20,28), (29,37), both sides for old, and all four bait combinations. Test both physical markers separately. For each marker issue both commands on paired copies of the same scene. This yields 128 executed probes per snapshot. The test harness determines site and command. Every learner evaluates the same resulting pulse and bait for a given probe.
2. Within each command pair, keep site, bait, polarity, noise flip and shadow draw identical. Reuse the scene bank across arms, checkpoints and branches. At the controlled site the pulse flips with command. At the shadow site it stays fixed. Preserve the original 1/8 noise rate. Hold the flip fixed across the two bait values of the tested site within a layout, side and other-site bait. This creates exact same-pulse pairs with opposite commands and opposite correct decisions at the controlled site. It changes dependence between test rows while preserving their marginal distributions. Resample whole roots.
3. **After generating the pulse**, read each command-indexed table twice. The aligned read uses the executed command. The inverted read substitutes its complement only in the lookup. The physical action, pulse, learned counts and outcome stay fixed. This is deliberate corruption of the command label, not a second environmental action. The blind table is read once. No learner sees the scoring bait or control assignment. Freeze each decision before payout.
4. Retain the counts, site and command of each assay cell. In an unobserved command–pulse cell the existing estimate is zero and the agent leaves. Keep these cases. Report accuracy by executed command and by the more versus less sampled command at that physical site, breaking frequency ties by command 0. Include both in the primary endpoint.

The task's controlled pulse follows `food XOR command XOR polarity XOR flip`. Under balanced commands, a pulse-only rule has 50% balanced accuracy by construction in this matched assay. A fixed command-specific rule may succeed when only one command is used. The paired command test therefore requires success on each command. The blind result is a calibration check. Treat the inverted read as a mechanism diagnostic since deliberate label inversion can amplify a contrast.

## Endpoints and approval rules

**Primary endpoint** is balanced stay-or-leave accuracy at tick 6 on the new marker after 4,096 true-reversal bouts. For each root and history, compute half the sum of stay-given-food and leave-given-trap percentages within command, then average the two commands equally. The primary paired contrast is active aligned accuracy minus shuffled-history aligned accuracy. This holds the test-time command correct in both arms.

**Decision-time test.** Within the active snapshot subtract inverted-read accuracy from aligned accuracy. Also report the interaction, this difference minus the corresponding difference for shuffled history. For the same-pulse pairs record the fraction with different decisions and the fraction with both decisions correct. Score each unordered pair once. A command-only rule can change decisions while failing to use the pulse. Report the fraction of fixed-command, opposite-bait pairs with both decisions correct as well.

| Proposed claim | Required 95% interval checks |
| --- | --- |
| Correct historical pairing improves decisions | Primary contrast wholly above +5 percentage points (pp), with aligned active accuracy wholly above 50% for each executed command. |
| Learner uses the current command with the pulse | Active aligned-minus-inverted effect and the history-by-readout interaction each wholly above +5 pp. Both-correct rates for same-pulse pairs and fixed-command pairs each wholly above 50% under aligned active reads. Require the historical pairing criterion first. |
| Effect follows the live contingency | Require the primary contrast above +5 pp also at old in final sham. At the shadow sites (old after reversal and new in sham), require the active-minus-shuffled accuracy difference and active aligned-minus-inverted effect within ±5 pp. Report all four site-by-branch cells. |
| Generality across marker identities | Require positive primary effects in A→B and B→A and their difference wholly within ±5 pp. Report both direction-specific command accuracies and polarity strata. |
| Passive comparisons | Require active aligned accuracy to exceed exact replay and blind by more than 5 pp separately for a claim of superiority over these controls. Report observer accuracy relative to 50% with a ±5 pp equivalence band. A successful labelled passive copy excludes an exclusive authorship interpretation. |

Use unrounded bounds. An upper bound at or below a superiority target misses that target. An interval crossing it is inconclusive. An interval wholly inside the equivalence band supports equivalence, one wholly outside contradicts it, and overlap is unresolved. Preserve every result. Failure on the less-sampled command limits the conclusion to familiar actions. If only inversion hurts, the result supports lookup sensitivity with insufficient evidence for the historical pairing claim. If the free-choice advantage disappears under matched commands, report that dependence on the original assay.

**Secondary outcomes** include the original free-choice first-probe share and accuracy, visit and switch rates, command coverage, stay with food, leave trap and earned energy per bout. Report checkpoint trajectories descriptively. Site selection and energy cannot rescue a failed primary decision test.

## Allocation, inference and audit

- Use **32,768 fresh independent roots**, 100000–132767 inclusive. Assign 16,384 each to A→B and B→A, split into 8,192 per polarity within each direction. Shuffle the four cells with seed 122012. Each root supplies every history, branch, test command and readout. Use distinct deterministic streams for world, scheduler, ties, replay, shuffling and test scenes.
- Every root remains in the denominator, including ties, failed acquisition, absent visits, missing commands, unchanged permutations and failed switches. Exposure subsets are descriptive. Recover missing or corrupt blocks deterministically before inference. Never substitute a new root.
- Use 10,000 paired whole-root bootstrap draws within the four strata, PCG64 seed 122013, equal cell weights and pointwise two-sided 95% linear percentile intervals. Keep all within-root comparisons paired. The historical contrast is the single primary test. Evaluate the mechanism claim only after primary success. Treat the other checks as limits on interpretation. No optional stopping.
- For a paired accuracy difference with root standard deviation 100 pp, approximate 95% half-widths are 1.08 pp pooled, 1.53 pp per direction and 2.17 pp for the directional difference. The interaction has a conservative 200 pp standard deviation bound, doubling these widths. These are planning calculations. Stage 11 free-choice accuracy supplies no expected matched-test effect size.
- After approval, use off-sample fixtures to verify the Stage 11 baseline, strict decision timing, missing-cell behavior, paired scene identities, balanced same-pulse and fixed-command pairs, the shadow response, label permutations, exact labelled reconstruction, unchanged world streams, no assessment updates and symmetric A/B relabeling. Require exact 50% blind accuracy on the balanced controlled-site assay. A failed invariant stops collection or invalidates the affected run.
- Archive protocol, implementation, verification, per-root counts and estimates, paired intervals, analysis and deterministic exports. Save full online and matched-assay traces for the 32 lowest roots per direction. Record deviations and obtain written approval for scientific changes before proceeding.
