# Stage 16 · Did exploration or the environment drive the decline?

**Approved v1.0 · Written approval recorded before implementation or collection.** The project owner approved the design in f0738f2 with the attribution correction below. This approval covers Stage 16 only. Any scientific change requires renewed written approval.

## Decision for review

When reserves fall, can a learner use the correspondence between **its own probe choices and their outcomes** to distinguish losses that depend on redirecting from losses that depend on a change in the environment? Does using that correspondence preserve future opportunities to act?

**Proposed primary test.** Compare survival over 4,096 bouts between agents trained with correctly paired and shuffled action–settlement histories. Require the lower endpoint of the paired 95% interval to exceed +2 percentage points. Every collapse counts.

Two further questions determine the interpretation. Does the observed difference in returns identify which intervention would prevent the decline? At the same current reserve, does reading the correct history lead to a better decision? Require all three results for the central interpretation. [Ordered decision rules](#7-decision-rules-proposed-before-collection) · [Four choices for approval](#approval-boundary)

[Stage 15](../15-reserve-trajectory/NOTES.md) motivates these choices.

- Changing deterioration to recovery changed 54.24% of supported decisions. Correct history yielded −0.00335 lifetime points over exchanging labels, with a 95% interval of −0.01001 to +0.00323. A change of action alone is weak evidence.
- Adding back direct fees changed 33,693 paid windows. A redirect also changes which marker is sampled, the command, the pulse, the settlement and subsequent learning. A fee refund cannot reconstruct the missed ordinary probe.
- The trajectory arm gained 1.30 lifetime points over greedy after reversal and lost 13.71 in sham. Only 32.99% of diagnostic positions remained eligible. Survival over all assigned lives is therefore primary. The sham cost and the preservation of usable opportunities must be visible separately.

The question follows the discussion of Bittorio, recurrent action and viability in *The Embodied Mind* (Varela, Thompson and Rosch, revised edition, pp. 156, 173 and 205–206), as scoped in [Stage 14](../14-exploration-and-viability/DESIGN.md). Does the relation between an action and what follows it matter to continued interaction? We supply a fallible comparison of experienced returns. The agent must learn what to do with it. The simulator alone can test what would have happened under another intervention. Even success would establish a narrow functional distinction in this arena.

## 1. One replacement within 144 states

Keep **4 reserve bins × 2 posted prices × 2 alternative-visit bins × 3 history codes × 3 token bins = 144 rows**. Use Stage 15 boundaries of 32, 64 and 128 for reserve, 8 for alternative visits, and 0, 1–16 or 17–64 tokens. Every trained arm has its own single 144 × 2 table with 288 values and 288 counts. Keep the two actions, evidence counts, command selection, stay rule, learning rule, practice length and probe budget. No ensemble, second learned head, new recurrent model or privileged feedback.

**A · Action and return.** At the start of bout t use the preceding 12 completed challenge bouts only. For each, retain whether the timing policy redirected (r = 1) or followed (r = 0), signed settlement y (−12, 0 or +12), and actual clipped reserve change. These are known at completion. Include the agent's own chosen action during training exploration. Acquisition contributes no energy history.

- Δ is current reserve minus reserve 12 bouts ago. A decline means Δ ≤ −12. For an intact window verify Δ = total settlements − 24 − paid fees − spill. The boundary is inclusive.
- Let n be the number of redirects, p the posted surcharge, X the sum of settlements on redirects and F the sum on ordinary probes. Compare **X/n − p** with **F/(12−n)**. Use signed integer cross products. The common base cost of 2 cancels. Gross settlements keep cap spill separate from probe quality. The decline trigger still uses the actual clipped balance.
- Use the same fixed buffer capacity as Stage 15. Replace each of the 12 scalar entries with a losslessly encoded finite event in the existing slot and scan the 12 entries on demand. No persistent second window or extra running estimates. This adds action–outcome information to the sensor, even though table size and buffer bytes stay fixed. Record the encoding and verify its round trip before training.

| Code | Rule, applied before seeing the next pulse | Interpretation available to the analyst |
| --- | --- | --- |
| 0 | Decline, both actions observed, redirect mean strictly lower | Redirects paid less |
| 1 | First 12 decisions, no decline, only one action observed, or equal means | No usable contrast |
| 2 | Decline, both actions observed, ordinary mean strictly lower | Ordinary probes paid less |

Archive each reason for code 1 separately. An unobserved alternative supplies no estimate. No forced visits to fill missing cells. This choice gives up Stage 15's explicit distinction between stability and recovery. The codes never identify a reversal, predict food or prescribe an action. A costly redirect may still buy worthwhile evidence. Both actions can perform badly in an unchanged world. Redirects are self-selected and a small number of observations can be misleading. A difference in observed means alone cannot establish a cause.

**A concrete input check.** Consider two unclipped windows starting at 128 with three redirects, price 4 and one successful stay among eleven leaves. Both end at 104 after 24 base units, 12 in fees and 12 of settlement. If the success followed an ordinary probe, redirects average −4 and ordinary probes +12/9. If it followed a redirect, both averages are zero. For a strict reversal of the comparison, repeat with two successes and ten leaves. Both end at 116. Placing both successes on ordinary probes gives code 0, placing both on redirects gives code 2. These are proposed sensor fixtures only. They do not label a cause.

## 2. Paired policies and controls

| Arm | What changes | Question |
| --- | --- | --- |
| A | True 12-bout correspondence | Can the learner use its action history? |
| P | Train and evaluate with within-window settlement assignments shuffled | Would the same observations and costs with broken correspondence work as well? |
| Aπ | Use frozen A weights, shuffle only the history input throughout a separate evaluation life | Does the acquired policy depend on correct pairing when deployed? |
| C | For decline, use code 0 if Δ + paid fees > −12, otherwise 2. Use 1 outside decline or during warm-up | Are direct fees alone enough to separate two kinds of decline? |
| T and N | Reproduce the original and fee-adjusted Stage 15 trajectory encodings on fresh roots | What is gained or lost by abandoning recovery as a separate code? |
| G, R and S | Ordinary greedy, one random opposite-site slot per 64 bouts, balanced scheduled sites | Does viability exceed simple restraint or remain competitive with scheduled exploration? |

A, P, C, T and N learn separately. Aπ has no training of its own. For a secondary control apply A's frozen table with code 1 on every bout, labelled AØ. M4 remains a historical reference. Preserve the independent labelled evidence copy for every physical history.

**How the shuffle works.** Keep the actual action positions, redirect count, total settlements, fee payments, actual Δ, eligibility, ordinary learner and time of the decision. Uniformly choose n of the 12 settlement indices without replacement to supply the putative redirect sum. The remaining settlements supply the ordinary sum. Allow the true assignment and equal-valued outcomes. Apply the fee to the original redirect count. Never reprice a life, reorder its physical observations or train the ordinary learner on fictitious outcomes. At n = 0 or 12 use code 1. The surrogate is a lookup intervention and may be physically unrealizable as a new time series.

Use pre-indexed independent shuffle draws by root and challenge bout, shared across arms and branches. P and Aπ use a fresh draw at each eligible lookup. All other randomness remains paired. They can encounter different later data after choices diverge. The exact single-decision test in section 5 removes this divergence at the scored decision and averages over the shuffle lottery. Report an additional deterministic control on those snapshots by assigning settlements in the original order rotated six places, including fixed aggregate outcomes. A result confined to a noisy control would be weak evidence. The shuffle can also weaken temporal consistency across overlapping windows. Report this limitation even if A wins.

## 3. Preserve the world and learning budget

Use the [Stage 15 protocol](../15-reserve-trajectory/DESIGN.md) and [shared transition](../../src/probing/discovery/revisit/pulse/viability.rs) unless explicitly replaced above.

- Each root has 512 protected ordinary acquisition bouts followed by a 4,096-bout finite challenge. Keep the physical old marker, both polarities, fair bait, shadow channel, positions, ties, 1/8 noise, tick 6 decision and tick 8 feedback. The hidden boundary b is uniform on 1–256. In reversal, control moves to the other marker at b. Sham retains the old mapping. The agent receives no signal of b, branch, polarity or remaining horizon.
- Cross branch with starting reserve 64 or 192 and surcharge 0 or 4. Reserve cap 256, base debit 2, additional fee only for an actual marker change from the proposal, then settle +12, −12 or zero. Count the fatal attempt. Death at debit prevents the pulse. Death at settlement ends the life. No reset, revival or top-up. Preserve S slot accounting even for command-only changes and exact matches.
- At most 64 optional redirects, including zero. Use the same pre-indexed alternative commands and exogenous draws by root, bout and site. No deadline, protected exploration quota, new reward or penalty. The evaluator alone can fork histories.
- Start timing values at zero. Use the inherited update with step size n^(−0.6) for the nth update of that state–action pair, discount 0.995 and training exploration 0.10. A bout ending alive earns one, collapse earns zero. Only timing values and counts persist between practice lives. Freeze after 256 episodes, follow on ties and continue ordinary evidence updates within each held-out life. Save epochs 0 and 64 for description only. No checkpoint selection.
- Compare complete lives on identical initial worlds. Keep real charges and every collapse in every arm. Never condition the main comparison on decline, reaching b, survival, trying both actions or learning the old preference.

## 4. Check causes independently of the sensor

**First diagnostic at b+12.** Save A immediately before b in every held-out root × initial reserve × price combination. The prefix must be identical in both branches. There are 131,072 assigned prefixes. A prefix already dead stays in the ledger. For a live prefix use the actual reversal branch's sequence of follow/redirect decisions for bouts b through b+11 as a fixed schedule. This is available only to the offline evaluator after the main run.

From the same pre-b snapshot make the following four 12-bout comparisons.

| Mapping | Replay the reversal schedule | Suppress all redirects |
| --- | --- | --- |
| Reversal | R1, must reproduce the actual reversal window exactly | R0, ordinary proposals throughout |
| Sham | S1, same binary schedule under the old mapping | S0, ordinary proposals throughout |

Hold the world, food, site noise, ties, command draws, starting evidence, reserve and tokens fixed at the fork. Each copy recomputes its ordinary proposal and stay decision from its own evolving evidence. A scheduled redirect means the opposite of that copy's proposal with its pre-indexed command. A suppressed redirect spends no token or fee. Only the binary schedule is fixed. Copying the realized pulse, settlement or stay decision would erase part of the effect being tested. S1 is a controlled replay, distinct from the untouched sham life.

If the schedule donor dies at any point through the twelfth settlement, record the death and mark the window incomplete for attribution. Never pad its actions. If another copy dies, preserve its fatal attempt and classify that comparison as truncated. Do not use a dead copy as a complete decline or as a negative example. Record all such outcomes and paired 12-bout survival separately. Do not run partial schedules through the classification below.

For four complete living windows, set each bit to 1 if the corresponding change is ≤ −12. Archive **all 16 patterns** in order R1, R0, S1, S0. The two clean contrasts require threshold crossing under both levels of the other factor.

| Pattern | What the interventions establish for this prefix |
| --- | --- |
| 1010 | Decline follows the redirect schedule in either mapping and disappears when redirects are suppressed |
| 1100 | Decline follows reversal with either schedule and disappears under sham |
| 1000 | Both reversal and the schedule are needed for the decline |
| 1110 | Either intervention can sustain the decline on its own |
| 1111 | Decline persists even in ordinary sham |
| Other | Report by bit pattern, including apparent protection by exploration and absence of decline |

These are causes of crossing a specified threshold under particular interventions. They do not partition every loss into two unique causes. Retain continuous reserve changes, effects of suppressing redirects within each mapping, reversal effects within each schedule, and their difference of differences. Repeat the four comparisons with the untouched sham schedule as donor. In this sensitivity analysis S1 must reproduce the sham life. Report pattern counts and continuous effects under each donor. Do not score S1 as a reversal observation. Donor choice can select schedules responding to the very change under investigation, so these are controlled schedule effects within the simulator. They cannot estimate the effect of assigning an independent schedule before b.

**Separate payment from displaced opportunities.** For each available scheduled window also replay the schedule with the physical surcharge waived, while keeping the original posted price, token use, evidence rule and schedule. Debit the base normally and recompute cap spill. Verify identical physical probes and settlements while both versions live. Report how often waiving fees alone removes decline, how often suppressing redirects is also needed, and their disagreement with arithmetic add-back. At price zero the fee intervention must be identical. Redirects can still change sampled outcomes at zero price.

**Approved correction · Separate three mechanisms.** Keep 1010 as a schedule-dependent pattern. It alone cannot distinguish a direct fee from the consequences of acting differently. For each mapping also record the fee-waived scheduled outcome (RW or SW). Compare end reserves on the same complete prefix with positive values denoting reserve lost.

| Question | Controlled reserve contrast |
| --- | --- |
| What changed with the environment? | S0 − R0 under ordinary action, SW − RW under the waived schedule and S1 − R1 under the paid schedule |
| What did the fee itself cost? | RW − R1 and SW − S1, holding the schedule and mapping fixed |
| What changed through the action itself, including displaced probes and subsequent evidence? | R0 − RW and S0 − SW at zero incremental fee |

Record signed effects and threshold crossings separately. Check the identity S0 − R1 = (S0 − R0) + (R0 − RW) + (RW − R1) on complete copies and show the alternative ordering through S1. Report interactions, protection, mixed effects and truncations. A controlled contrast is specific to that intervention and prefix. No observed difference, classification, replay, or policy advantage automatically identifies a cause. The two-class sensor check remains as specified. It cannot establish that the agent represents all three mechanisms independently.

**Score the sensor before the next action.** Use only the actual A reversal history at b+12 to predict the two clean patterns. Score code 0 as schedule-dependent and code 2 as reversal-dependent. Code 1 earns half credit for either class. Balanced accuracy is the unweighted average of both class means. Compare against the exact expected score of shuffled assignments on those same histories using the enumeration in section 5, independent of token availability. If the true code abstains on a tie, still enumerate the shuffled possibilities. Include living complete cases with zero tokens for this sensor check and mark them unavailable for decisions. Report confusion counts, abstentions, coverage and conditional accuracy. Separately show free and paid results, both directions, and the subset with at least two examples of each action. No sensor threshold fitting or post hoc reversal of the labels.

The two clean classes are conditional diagnostic populations. Each must cover at least **1% of the 131,072 assigned prefixes and 64 of 128 panels** for a two-source claim. Report an all-prefix signed score as well, giving +1 for correct, −1 for incorrect and zero for abstention, other patterns, truncation or death. Never recode ambiguous histories as environmental deterioration.

## 5. Does correct pairing improve a decision at the same reserve?

Schedule two read-only decisions in every untouched A life, at **b+12 and b+48**, before debit and before the pulse. The first uses exactly the window in section 4 on reversal. The second tests persistence under the actual history. Do not apply the first window's causal label to the later decision. Use the same offsets in sham. This gives **524,288 assigned positions**. In the first window the natural sham history may diverge from the scheduled S1 replay. Use the natural history for the sham decision test. Record dead, out of tokens, incomplete history and eligible in that order. Death on the scored attempt counts as an eligible attempt if a token was available at its start.

For each eligible position, hold exact reserve, price, tokens, ordinary evidence, proposal, ties, prior physical history and future draws fixed. Read all three history codes through the same frozen A table. Record actions, values, the redirect-minus-follow gap, update counts, ties and unseen cells. Let d be the actual binary choice. Enumerate all equally weighted subsets of n settlement indices from 12, at most 924, and recompute the code and action. Let q be the exact fraction choosing redirect. Keep the identity assignment. If the decline trigger is absent or there is only one action type, q equals d. No random subset is selected for this estimate.

Use Stage 15's three 256-bout futures starting at the scored decision. F follows, X redirects, and M performs X's first physical action while omitting only its first evidence and visit update. M retains the same command, pulse, stay, settlement, fee, token use and physical sensor event as X on that first attempt. Resume frozen A with its true rolling history in each copy thereafter. Any shuffled label affects the first lookup only. Count attempts started alive, including fatal attempts. Never extend a collapsed life. The selected F or X continuation must reproduce the main life through the earlier of death or the 256-bout horizon.

Express each future as 100 × attempts / 256. Define D = X − F and I = X − M. The following means always divide by **all assigned positions** in the stated stratum. Unavailable positions contribute zero.

| Estimate | Per-position contribution | Interpretation |
| --- | --- | --- |
| Correct pairing gain | (d − q) × D | Value of true correspondence over randomly reassigning the same settlements |
| Net value of selected redirects | d × D | Physical benefit or cost against following |
| Retained evidence contribution | d × I | Increment from updating ordinary evidence given the same immediate physical action |
| Change in redirect rate | 100 × (d − q) | Whether the true sensor simply redirects more or less |

**Separate useful allocation from a change in frequency.** Within panel, branch, starting reserve, price, offset, exact current reserve, alternative-visit bin and token bin, group eligible declining windows with both actions observed, including ties. Within each group subtract its own mean from d − q before multiplying by D. This is the difference of two within-group allocation effects, each relative to its own mean redirect rate. Each centered contrast sums to zero before weighting by D. A singleton or constant contrast gives zero. Keep zeros for all other assignments. Count members of groups with varying d − q. Require at least 1% of all positions and 64 panels for a claim about allocation at matched reserve. Repeat with exact token counts and without cap contact as separate sensitivity checks. Never widen matching bins to obtain a result.

**Connect decisions to the controlled losses.** At reversal b+12 report the three future contrasts for 1010 and 1100 separately and together. Give both the contribution per 131,072 assigned prefixes and the conditional class means. Out-of-token members remain in the class with zero opportunity. For each class require at least 0.5% of assigned prefixes and 64 panels with a token and both action types observed for an action-level interpretation. Compare code 0 and code 2 on the exact same eligible snapshots in each class. Report disagreement, both directions and support for both actions during training. A contrast on an unseen row cannot establish learned discrimination. Also report disagreement restricted to snapshots where both actions have positive training counts in both rows. No assumption that redirecting is always beneficial after a reversal.

Report every measure separately by branch, offset, posted price and physical direction. Show the pooled 256-bout gains in bouts as well as points. The fixed six-position rotation uses the same futures, replacing q with the rotated action in the pairing and centered contrasts. Report A minus AØ for lifetime and end survival to show what happens when this trained policy loses all access to the contrast. These diagnostic calculations never feed evidence into a main life or change a training table.

## 6. Viability and preservation of opportunities

**Primary endpoint.** For each complete challenge record V = 100 × bouts started alive / 4,096. The primary contrast is paired **V(A) − V(P)**. This measures the value of access to correct correspondence across training and deployment. Aπ isolates removal at deployment in the same trained table. Count all assigned roots, all contexts and all deaths. No restriction to surviving pairs. Two points correspond to 81.92 bouts.

Measure the fraction alive with at least one token immediately before b, b+12 and b+48. An agent already dead or exhausted contributes zero. Report the corresponding fraction alive with at least eight tokens, total tokens left among survivors and tokens stranded at death. Distinguish never redirecting, using all tokens, fees paid and ordinary opportunities displaced. Report interventions per 1,000 living bouts both pooled and equally weighted by life. More unused tokens alone do not establish viability.

For every arm report survival curves, final survival, debit and settlement deaths, collapse before b, deaths in the initial 12 bouts, reserve averaged over all 4,096 bouts with zeros after death, settlement, spill, actual debit and loss below zero. Separate early spending from spending after b. Report the first completed visit to the physical new marker after or at b. Retained switching requires initial strict old preference, that visit, final strict new preference and survival. Score reversal minus sham as in Stage 15. Preserve the acquisition, 64, 256, 1,024 and 4,096 frozen preference and matched stay/leave assays. Report survivor accuracy and alive-and-correct over every assignment separately. Stay/leave remains secondary.

## 7. Decision rules proposed before collection

All margins below are in percentage points of the indicated outcome. Use unrounded paired two-sided 95% percentile intervals. For a lower-bound requirement the lower endpoint must strictly exceed the stated margin. If the upper endpoint is at or below the margin, the criterion misses. Otherwise it is inconclusive. For equivalence require the complete interval strictly inside the band. Insufficient support is a separate result. Report every check in order. A later row is exploratory after the first row that does not pass. All checks within a row are required.

| Order | Permitted conclusion | Requirements |
| --- | --- | --- |
| 1 | Correct correspondence improves whole-life viability | Lower bound of V(A) − V(P) above +2 pp. Also show its size in bouts and the zero margin. A smaller positive gain misses the practical target if its upper bound is ≤ +2. |
| 2 | The sensor separates the two controlled sources of decline | Both clean classes pass the section 4 support rule. Balanced accuracy lower bound above 55%, and its advantage over exact shuffled assignment above +5 pp. Require each class's half-credit mean above 50% by lower bound. |
| 3 | The learned policy uses the distinction advantageously | Lower bound of V(A) − V(Aπ) above zero. Both clean classes meet action support. In each, the code 0 versus 2 disagreement lower bound exceeds 5% among eligible mixed windows with both rows sampled on both actions. Require at least 64 panels and 0.5% of assigned prefixes per class even after this training-support restriction. The correct pairing gain on the two clean classes together, divided by all 131,072 prefixes, has a lower bound above zero. |
| 4 | Correct pairing improves allocation and selected exploration pays | Both overall correct pairing gain and the centered allocation effect have lower bounds above zero. Meet section 5 matching support. Net selected redirect value has a lower bound above zero. A separate claim that retained evidence helps requires its own lower bound above zero. |
| 5 | Benefits extend beyond the shuffled comparator | Whole-life A minus T, N and C each above zero by lower bound. A minus G above zero overall, A minus R and S each above −2 pp. In each branch require A minus G above −2 pp. Require reversal-minus-sham retained switching A minus R above −5 pp. |
| 6 | Opportunities are preserved and the effect generalizes | A minus P for alive with at least one token at b+48 above zero by lower bound. V(A) − V(P) positive by lower bound in both A→B and B→A, with their difference interval inside ±5 pp. |

The full claim requires all six rows. The retained evidence subclaim is reported separately. A positive lifetime contrast alone could reflect restraint or susceptibility of the shuffled comparator to noise. High sensor accuracy alone concerns the supplied rule. Action flips alone concern sensitivity. If classification succeeds only in paid contexts, report the fee dependence and withhold a price-independent interpretation. To claim discrimination without direct fees, repeat row 2 within the free stratum with the same percentage thresholds and panel requirement, using 65,536 assigned prefixes. This cannot rescue a failed pooled result.

Prespecify the following negative readings. If the primary interval crosses zero, the survival benefit is unresolved. If it lies below zero, correct correspondence was harmful relative to P. If A beats P but fails against Aπ or the matched allocation test, the mechanism remains unresolved. If apparent survival gains accompany worse retained switching or a sham loss beyond its margin, report the trade-off explicitly. If the controlled causes are too rare, report their frequencies and stop the attribution claim. Do not pool mixed cases into either clean class.

## 8. Allocation, precision and audit

- Use **128 independent panels**. Practice roots 400000–432767 and held-out roots 440000–472767, consecutive blocks of 256 per panel. Balance eight repetitions of the 32 practice cells per panel. Hold out 64 roots per direction × polarity cell per panel, hence 16,384 per physical direction. Every test root supplies all eight contexts, so each arm contributes 262,144 lives. All policies use identical practice assignments where applicable and identical evaluation worlds. These ranges are fixed by approval.
- Use SplitMix64 assignment keys 1700000 + panel and 1800000 + panel for practice and evaluation. Preserve the inherited world, boundary, schedule, tie, command and training streams on new roots. Reserve a separate shuffle namespace with tag `0x1601_0000_0000_0000` XOR (root shifted left 12 bits) XOR (bout − 1). Use rejection-sampled Fisher–Yates on indices 0–11. Do not consume any physical draw for the shuffle. Verify disjointness against prior stages and all active namespaces on off-sample fixtures after approval.
- Average within each panel with equal weight across roots and assigned contexts. Resample 128 whole panels with replacement for 10,000 draws, PCG64 seed 162016 and linear percentile interpolation. Keep every paired arm, branch, price, reserve, direction, checkpoint and evaluator copy together. Compute matches within panel before resampling. Recompute ratios and class means by pooling selected numerators and denominators in each draw, then equally weight the two classes. A zero denominator makes that interval inconclusive. Intervals are pointwise within the fixed sequence. No individual-bout bootstrap, adaptive sample size, optional stopping or threshold selection.
- For planning, between-panel standard deviations of 5 and 10 pp give approximate 95% half-widths of 0.87 and 1.73 pp for mean contrasts. Clean-class prevalence and ratio precision remain unknown. A missing class or weak support is scientifically informative.
- After written approval and before training, require off-sample tests of 144 rows, unchanged memory allocation, exact T/N/G bridge, threshold and tie examples, missing-action handling, cap spill, debit and settlement death, zero-price identity, permutation frequencies against exhaustive tiny cases, equal assignment probabilities, no use of current or future feedback, and independence of shuffle and world streams. Verify that a sham with the old mapping held fixed reproduces the corresponding unchanged trajectory and that all-follow schedules reproduce the suppression arm. Confirm no evaluator path mutates a main life.
- During collection require equal pre-b states across paired branches, exact factual replay, consistent labelled copies, first-action identity for X/M, conservation of every reserve ledger and complete counts for all assignments. Instrument failures stop interpretation. Preserve failed checks. Any scientific amendment requires fresh written approval.
- Archive the approved revision, assignments, table values, update counts, occupancy, action schedules, life and death records, diagnostic eligibility, actual action–settlement windows, all pattern counts and truncated cases, continuous factorial outcomes, fee interventions, F/X/M outcomes, exact shuffle probabilities, matching and support counts, panel estimates and full-precision intervals. Keep full traces on the lowest held-out root of each direction in every panel. Shard and checksum archives. Verify disk space before collection, independently reconstruct the sampled traces and regenerate the report from the archived files. Keep the existing Stage 15 archive closed.

## Approval boundary

The following four choices were approved together.

1. Replace the three trajectory labels with comparative return on redirected versus ordinary probes, retaining one 144-row table and explicitly pooling ambiguous histories.
2. Use the paired schedule × mapping interventions and a separate fee waiver to check sources of loss. Retain mixed, truncated and unidentified cases.
3. Use A versus trained shuffled P as the primary comparison, with frozen Aπ, fee-only C, T, N and simple policies as safeguards. Require matched decision value before claiming useful attribution.
4. Keep 128 new panels, the +2-point lifetime target, the support and branch safeguards, and all assigned lives including every collapse.

**Written approval and binding clarification.** Preserve 144 states and 288 state–action entries (two choices per state), 128 panels, 32,768 fresh held-out roots and the separate 32,768 practice roots. Use paired whole-life A minus P as primary. Its two-sided 95% interval must lie entirely above +2 percentage points. Keep every assigned root including every collapse in all overall denominators. Implementation and collection may begin only after this approval is committed to the repository.
