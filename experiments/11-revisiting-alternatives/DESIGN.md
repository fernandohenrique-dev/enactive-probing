# Stage 11 · Can revisiting alternatives break persistence at the old marker?

**Approved v1.0.** The project owner authorized implementation and collection. Record surprise alarms and deadline fallbacks separately. Each intervention redirects exactly 64 probes per continuation. An eligible alarm at offset 64 counts as surprise. Only an absent alarm counts as a deadline.

## Question and scope

Does a policy that revisits the currently unchosen site reduce persistence at the old marker and allow the same learner to select the newly informative marker before receiving feedback in a fresh encounter? At equal sampling cost, does timing those visits by surprise improve discovery over random timing?

The learner can use outcomes of earlier bouts. The primary choice in each frozen test occurs before that bout's pulse or payoff. A second decision follows the pulse and precedes payoff. Discovery here means a change in retained probe preference. Inferring an unseen reversal before experiencing any consequences would be a different claim.

In [Stage 10](../10-self-directed-reversal/README.md), 29,104 of 32,768 learners never sampled the alternative after reversal. Of the 257 qualifying switches, 254 had a matching passive pattern. The active effect of +6.02 percentage points included a 5.28-point decline in sham. These findings motivate a direct measure of persistence, a sham comparison, and independent checks of passive learning. The link to Varela, Thompson and Rosch is the question of how a learner's actions shape the subsequent history through which it revises a distinction (*The Embodied Mind*, revised edition, chapter 8, pp. 151–156 and 173).

## One history per block

Keep the [Stage 10 environment](../10-self-directed-reversal/DESIGN.md), including the binary action-dependent pulse, independent shadow command at the other site, fixed polarity, 1/8 flip probability, equal bait priors, training cells 16 and 24, one probe costing 2, and terminal bait feedback of ±12 at tick 8 even after leaving at tick 6. Only staying earns the signed payoff. Keep all bouts regardless of energy.

Start empty. Run 512 ordinary self-directed Stage 10 bouts once per root. Save the complete active, replay and action-blind histories, the surprise record described below and the random-stream positions. Freeze one common baseline assay. Fork this history into three active policies, each with true reversal and sham. Run 4,096 bouts in each continuation. The **old marker** always means the physical marker initially under control. Its complement is the **new marker** even in sham. Only true reversal moves control to the new marker.

The experimenter enables the two revisit schedules at the same boundary in both conditions. This tests an intervention at a known experimental time. It cannot establish detection of an arbitrary change time. The learner receives no condition, phase, old/new label, switch message or latent bait. Use bout- and physical-site-indexed draws for side, bait, shadow, flip and tie breaks shared across policies and branches. Isolate the scheduling and replay streams. Diverging choices must leave later world draws aligned.

## What triggers a revisit?

Before every online pulse, record the ordinary Stage 10 greedy site and command with the existing tie rule. Call the other site the **alternative**. On a scheduled revisit, replace this choice with the alternative and a fair binary command. Share this command draw by root and window across the two revisit policies and branches. The alternative can be the old marker once a learner adapts. Every other bout uses the ordinary choice.

| Active policy | When a probe is redirected | Budget per continuation |
| --- | --- | ---: |
| Stage 10 baseline | Always use the ordinary choice. Natural changes remain possible. | 0 overrides |
| Surprise-timed revisits | Use the first eligible alarm in each consecutive 64-bout window. If none occurs, redirect the last bout of that window. | 64 overrides |
| Randomly timed revisits | Independently draw one uniform offset from 1 through 64 in each window before observing its outcomes. Use the same offsets in reversal and sham. | 64 overrides |

Each override replaces one ordinary probe. Each policy gets exactly 4,096 probes. The two interventions redirect 1.5625% of them. This budget holds the number of opportunities fixed while varying their timing. The deadline is an explicit part of the surprise policy. Report alarm and deadline counts separately. If all redirects occur at deadlines, the comparison describes periodic versus random timing.

**Surprise signal.** For every selected site, after the pulse and before its outcome, compute the existing smoothed food probability for that marker, executed command and observed pulse, `p = (food_count + 1) / (food_count + trap_count + 2)`. At tick 8 record the squared prediction error `(food_indicator - p)^2` using the pre-update prediction. Keep the last 16 such errors for each marker across acquisition and continuation, including redirected probes. At the start of a bout, an alarm is eligible when the ordinary choice's marker has 16 records and their mean is at least 0.20. A window can redirect only once. This measures recent predictive surprise. A calibrated 7/8 versus 1/8 predictor has expected squared loss about 0.109, and a 50/50 predictor has loss 0.25. The threshold is an approved design choice between these references.

Keep all learned counts. Update only from the executed action on the selected site. No forgetting, restart, exploration bonus in learned values or forced state change. Only the 16-error monitoring window ages out observations. Preserve the original stay rule. [M4](../07-active-probing/README.md) stays a historical reference with its existing policy and no Stage 11 arm.

## Passive controls and frozen assays

For each active continuation, provide its own exact yoked replay and action-blind observer. Each receives the donor's selected marker, movement, cost, response, signed terminal outcome, timing and order. Exact replay associates each record with a fair independent command drawn before response, shared across matched branches and policies. The action-blind observer pools counts across commands. Hide the donor command, ordinary proposal, alarm, override flag and schedule from both observers. Each inherits its corresponding passive acquisition counts and updates only from its own donor. A passive effect may arise through the donor's sampling history. Measure it even if it exceeds the active effect.

At baseline and after 64, 128, 256, 512, 1,024, 2,048 and 4,096 continuation bouts, use the same 32 Stage 10 held-out scenes per root crossing four layouts, both sides and both sites' bait types. Share scene noise and tie draws across all snapshots. Disable overrides, alarms, updates and changes to training streams. Each learner selects its own first probe before the pulse. Only then deliver the live channel for the secondary decision. The final checkpoint is confirmatory. Intermediate trajectories are descriptive.

## Primary endpoint and denominator

For each root, policy and branch, score one **retained switch** when all three conditions hold.

1. The common pre-boundary assay chose old in at least 17 of 32 scenes.
2. The active learner executed at least one post-boundary new-site probe, whether redirected or ordinary.
3. The final frozen assay chose new in at least 17 of 32 scenes with redirection disabled.

For a passive switch apply the same preferences to that observer's own assays and require at least one corresponding exposure in its donor trace. A tie fails the preference test. Every root stays in every rate, including baseline failures, ties, never-visitors and non-switchers. Missing or corrupt blocks invalidate the analysis until deterministically recovered. Never replace or discard a root.

Let **D** be 100 times the mean of the within-root switch indicator in true reversal minus that in sham. The **primary contrast** is D for surprise-timed revisits minus D for the Stage 10 baseline. The prespecified timing contrast is D for surprise minus D for random. Also report random minus baseline. Compute contrasts within roots before aggregation. Compare each active D with the D of its own exact replay and action-blind observer.

Report four exhaustive categories per policy and branch, using the full denominator. Count never visited new, visited without a retained switch, switched without passive reproduction, and switched with reproduction by either observer. Split the last group into replay only, blind only and both. Flag baseline failures separately. Right-censor first visits at 4,096. Record first ordinary new-site selection, first redirected visit, subsequent ordinary returns, and new-site share among ordinary choices in the last 512 bouts.

**Persistence** is baseline old preference followed by final old preference in true reversal, divided by all roots. Report separately the subset with zero new-site probes. To distinguish changed valuation of new from simple loss of confidence in old, repeat the final frozen choice with only new-site counts restored to their pre-boundary values. Report the paired change in new-site share. This diagnostic holds observed history fixed. It cannot reconstruct a different online trajectory.

## Approved decision rules

Use percentage points (pp) and unrounded two-sided 95% intervals. A superiority rule requires the lower bound to exceed its threshold. Equivalence requires the entire interval within the stated band.

| Claim | Required evidence |
| --- | --- |
| Surprise-timed revisits reduce trapping and improve discovery | Primary contrast above +5 pp, true-reversal switch gain over baseline above +5 pp, and reduction in true-reversal persistence above +5 pp. Require positive D, baseline old choice above 50%, final true-reversal new choice above 50%, and final sham old choice above 50%. |
| Surprise timing adds value | After the primary criteria pass, require surprise minus random D above +5 pp and a positive true-reversal switch gain over random. Require actual alarm use and report its frequency. A timing advantage applies to the complete alarm-plus-deadline policy. |
| Random revisits help | Apply the baseline and preference criteria separately to random as a prespecified secondary comparison. If both improve and the timing contrast lies wholly within ±5 pp, report comparable benefit at this budget. |
| Own-action attribution | For the policy being interpreted, require its active D minus each passive D above +5 pp and each passive D within ±5 pp. Also require each passive observer's true-minus-sham final new-choice share within ±5 pp, preserving the Stage 10 calibration check. Report these pooled and by direction. |
| Directional generality | For each claimed contrast require a positive effect in A→B and B→A and their difference wholly within ±5 pp. Require the corresponding passive checks within each direction for direction-general attribution. |

If visits rise and frozen switching fails, report increased coverage alone. If a superiority interval ends at or below the threshold, report failure to reach the target. If it crosses the threshold, report uncertainty. A wholly negative interval favors the comparator. For equivalence, distinguish intervals wholly outside the band from inconclusive overlap. Report all failed checks. A passive failure limits own-action attribution even when revisiting helps. The secondary outcome cannot rescue the primary verdict.

**Secondary outcome.** Report per-root balanced stay-or-leave accuracy after the pulse at tick 6, its two components (stay with food and leave a trap), and earned energy per bout after probe cost. Compare final true reversal with sham and each intervention with baseline. Keep decision accuracy separate from discovery.

## Sampling and expected precision

Use 32,768 fresh independent roots, 60000–92767 inclusive. Balance 16,384 A→B and 16,384 B→A, each split evenly by polarity. Shuffle the four equal cells with seed 112011. Every root contributes every policy and branch. The six active continuations per root and their passive observers are repeated measurements. Count each root once.

Use 10,000 paired bootstrap replicates with PCG64 seed 112012, resampling whole roots within each direction-by-polarity cell and weighting the four cells equally. Retain branches, policies, observers and checkpoints together. Use linear percentile interpolation and pointwise 95% intervals. Test the primary claim first and timing superiority second. Report all other contrasts as prespecified supporting analyses. Freeze the sample and thresholds before collection.

These are analytic planning widths around unknown effects. For a paired switch contrast with block standard deviation 100 pp, the approximate 95% half-width is 1.08 pp pooled, 1.53 pp per direction and 2.17 pp for the difference between independent directions. At the conservative 200 pp bound for a difference of two paired switch differences, the widths are 2.17, 3.06 and 4.33 pp respectively. A single passive D is bounded by ±100 pp per root. These estimates use 1.96 times the standard error. They do not predict effect sizes or guarantee equivalence.

## Verification and record after approval

Use off-sample fixtures to check shared history, no branch cue, strict temporal ordering of error and trigger, exact budgets, deadline accounting, symmetric relabeling, replay isolation, common world streams after divergent probes and immutable assays. Reproduce the archived Stage 10 baseline on its original inputs as an instrument check only. Preserve per-root assignments, checkpoint summaries, trigger and visit counts, switch classifications, paired analysis, and complete event traces for the lowest 32 roots per direction. Document any deviations before interpretation. Changes to the scientific protocol require renewed written approval.
