# Stage 15 · Does the path to the same reserve change when exploration pays?

**Approved v1.0 · Written approval received before implementation.** The project owner approved the full design and all four proposed points in draft 4f342c8, authorizing implementation and execution. No changes to the scientific protocol.

## The decision

At exactly the same current reserve, does a frozen timing policy treat a recent net recovery, a roughly stable balance and a net deterioration differently? When the policy changes its mind, does it redirect in histories where the benefit of doing so is greater? Does this improve lifetime over an entire challenge, including lives that end too early to provide a history?

Separate **sensitivity**, **useful timing** and **whole-life viability**. A positive result in one cannot substitute for another. We supply the temporal measurement. The learner must acquire its consequences. We make no prediction that deterioration should always increase exploration. Trying an alternative can be urgent or unaffordable.

The [inspection](../../reviews/stages-10-14/README.md) found that 28,719 of 32,768 Stage 14 reversal roots had received no changed feedback before the diagnostic decision. Its protected prefix also lacked a natural reserve path. The full learner beat exchanged schedules by 8.069 lifetime points, trailed greedy by 2.954 and missed the timing test. The sham loss matters as much as the reversal gain. This study keeps those results closed.

The motivation is the relationship between recurrent interaction and continued viability discussed by Varela, Thompson and Rosch in *The Embodied Mind* (revised edition, pp. 156, 173 and 205–206). The experimental claims concern a supplied sensor and a learned binary choice. They cannot show that the learner invented the categories, acquired biological autonomy or discovered its own objective.

## Preserve the model budget

Use the [Stage 14 engine and learning rule](../14-exploration-and-viability/DESIGN.md) as the reference. No additional table, trainable parameter, hidden state, network, action, training episode, discretionary token or observation per bout. Each learned arm has its own single 144-row timing table, two actions, 288 action values and 288 update counts. Never combine the arms into an ensemble.

| Input to timing | L · Stage 14 reference | B · Matched error control | T · Trajectory | N · Price-adjusted trajectory |
| --- | --- | --- | --- | --- |
| Current reserve | Four original bins | Same | Same | Same |
| Quoted surcharge | 0 or 4 | Same | Same | Same |
| Alternative visits | 0–7, 8–31, 32+ | 0–7, 8+ | Same as B | Same as B |
| Recent history | 16-bout prediction error, two bins | 12-bout prediction error, three bins | 12-bout reserve change, three bins | 12-bout change with redirect surcharge added back, three bins |
| Tokens | 0, 1–16, 17–64 | Same | Same | Same |

L uses 4 × 2 × 3 × 2 × 3 rows. B, T and N use 4 × 2 × 2 × 3 × 3. Reuse the existing 16-entry rolling error buffer and its running sum and index. B, T and N need only 12 entries. The current reserve and remaining tokens already exist. Record additional audit fields outside the policy. The ordinary command–pulse evidence table, stay rule, reward and greedy proposal remain identical.

**Trade-off.** T gives up the error flag and the distinction between moderate and extensive alternative sampling. Comparing T with B holds window length, exposure bins and state cardinality fixed. Comparing T with L measures the practical cost or benefit of replacing the original encoding. Neither comparison alone identifies the effect of the trajectory label. A separate intervention below changes just that label in the same frozen T policy.

## What the three histories mean

Let E(t) be the actual reserve immediately before paying for challenge bout t. E(1) is the assigned starting reserve. At the decision for t ≥ 13, read only completed bouts t−12 through t−1. For a living agent,

    Δ = E(t) − E(t−12)
    ΔN = Δ + sum of paid redirect surcharges in those 12 completed bouts

| Code | T using Δ, or N using ΔN | B using mean squared prediction error |
| --- | --- | --- |
| 0 | Deteriorating, change ≤ −12 | Below 0.10 |
| 1 | Approximately stable, −12 < change < +12 | At least 0.10 and below 0.20 |
| 2 | Recovering, change ≥ +12 | At least 0.20 |

A 12-bout window costs 24 base units. Two net positive settlements of 12 offset that cost in the absence of surcharges and clipping. One settlement in either direction sets the proposed margin. Stability means **near-zero net change**. It can include oscillation. Recovery and deterioration refer to direction over the window, without requiring monotonicity or a prior deficit. Archive within-window range, total absolute changes and both six-bout changes for interpretation only. Never tune the window or thresholds after seeing performance.

No energy history is manufactured during protected acquisition. For bouts 1–12 B, T and N use code 1 with an audit-only incomplete flag. They may act immediately. No extra missing-state bin. L retains its original acquisition error window. Count early redirects and deaths separately. Report those outcomes and keep them in lifetime. An incomplete window never qualifies as observed stability.

For live completed windows, verify Δ equals earned settlement minus base expenditure minus paid surcharge minus spill at capacity. Log each term, including zero, and flag any contact with 256. T uses the actual clipped path. N corrects only the direct surcharge and retains the base cost, spill and consequences of the action. N is an accounting control. It is not the counterfactual world in which redirects were free. At price zero T and N give identical codes on identical histories, though separately trained tables may differ.

## World, learning and comparisons

- Keep 512 protected ordinary acquisition bouts and a 4,096-bout finite challenge. Initial reserve 64 or 192, cap 256, base cost 2, extra marker-redirect price 0 or 4, stay settlement ±12, leave settlement zero, noise 1/8, decision tick 6 and feedback tick 8. Debit first, then settle. Death at either step is absorbing. Count the fatal attempt. No return, replenishment at the boundary or hidden switch signal.
- Preserve the physical old marker and its complement, balanced A→B and B→A, both polarities, fair bait, original positions, shadow channel, world and tie draws. Hidden boundary b is uniform over bouts 1–256 per root. True reversal starts at b. Sham remains unchanged with the same silent boundary. Every test root supplies all eight branch × starting reserve × price contexts.
- At every eligible decision, follow the ordinary proposal or replace it with the opposite site and a pre-indexed fair command. At most 64 redirects, possibly zero, no alarm or deadline for learned arms. Identical exogenous site draws and commands for counterfactuals. The controller has no access to b, absolute time, branch, polarity, latent outcome, future draws or scoring labels.
- Train L, B, T and N separately on the same practice assignments with the exact Stage 14 tabular update, initial zero values, n^(−0.6) step size, discount 0.995, training exploration 0.10, reward 1 for finishing alive and zero for collapse. Only timing values and counts persist between lives. Freeze at 256 episodes, deterministic ties follow. Save checkpoints 0 and 64 for description only. Ordinary evidence continues to update within each held-out life. No best-checkpoint selection.
- Keep G (ordinary greedy), R (random opposite-site slot in each 64-bout window), S (balanced site slots with random commands) and Y (T schedules exchanged reciprocally between adjacent roots within panel, direction, polarity and context). Use the Stage 14 accounting for S and for donor and recipient deaths. Y matches planned schedules only. Report realized counts and censored slots. M4 remains historical. Keep the labelled evidence copy as an implementation check.
- **Two separate uses of matching.** Whole-life comparisons pair the same initial history and world. Later reserves and actions can diverge. The decision tests below require equality of the exact current energy integer. A shared energy bin alone never qualifies.

## Test 1 · Can the same table distinguish the three paths?

Use an isolated, read-only input test. For each frozen T table independently check the following three paths ending at the same E, for E = 64 and 192. Construct four blocks of six completed ordinary probes each. A leave costs 2 and a successful stay nets 10. A block with one successful stay and five leaves has net zero. Put successes in positions 3, then 5 if a second is required. Use no redirects or clipping.

| Path | Successes in four consecutive six-bout blocks | Reserve at start | Reserve halfway | Reserve now | Last 12 change |
| --- | --- | ---: | ---: | ---: | ---: |
| Stable | 1, 1, 1, 1 | E | E | E | 0 |
| Recovering | 0, 1, 2, 1 | E | E − 12 | E | +12 |
| Deteriorating | 2, 1, 0, 1 | E | E + 12 | E | −12 |

Each path has the same total number of stays, leaves, base charges and net payoff. For the lookup grid cross those paths with both prices, both alternative bins and 64 or 8 tokens left. These are synthetic sensor inputs. Any prior token spending precedes the constructed path. Also check all three codes on identical frozen live snapshots by changing only the history coordinate. Hold the complete ordinary learner, proposal, reserve, price, token count, exposure, ties and future draws fixed. Never write a synthetic observation into a live history. The constructed paths test the sensor and table lookup. They are not evidence of naturally occurring trajectories or useful behavior.

There are only two actions. Three different actions in one triplet are impossible. For each pair of codes report disagreement in the greedy action, both flip directions and the change in Q(redirect) − Q(follow). Report all ties, unseen cells and both-action sampling. Use the natural-support checks below to assess whether the third code is behaviorally distinguishable across contexts. Q gaps are descriptive and cannot rescue identical actions.

## Test 2 · Does the correct history improve the decision at the same reserve?

**Primary assay.** Save T’s actual finite-life state before the decisions at b+12 and b+48. All 12 observations in a complete first window are from the new mapping in true reversal. Sham uses the identical offsets. The simulator schedules these read-only forks. No probe is forced in the main life. An agent that died, has no token, or lacks a complete window contributes zero incremental opportunity at that checkpoint. Count each reason separately. A death before the boundary is still a study outcome.

For every eligible snapshot run three 256-bout futures starting with the scored decision, with identical subsequent exogenous draws.

| Future | First action | What persists |
| --- | --- | --- |
| F | Follow | Ordinary update and measured reserve change |
| X | Redirect | Ordinary update and measured reserve change |
| M | Same physical redirect as X | Same charge, command, pulse, stay, settlement, token use and reserve change. Omit only the first command–pulse outcome from the evidence table and its visit count |

After the first decision resume the identical frozen T policy with normal evidence and reserve updates from each resulting state. M retains the physical consequence in the reserve buffer. Hiding that consequence would fabricate a different path. If the debit kills X, M dies identically. Never expose these futures to training or the main life. Score 100 × bouts started alive / 256. Let D = X − F, I = X − M and d equal T’s original redirect decision (0 or 1). The two forks F and X suffice to score any different first-action lookup. The recipient always retains its real history for subsequent decisions.

**Exact matching and label exchange.** Within each trained panel, branch, starting reserve, price and checkpoint, group eligible T snapshots by exact current E, alternative-visit bin and token bin. Groups hold all other timing coordinates fixed. Define p as the mean of d in that group. This is the expected redirect probability if the observed trajectory codes were randomly permuted within that group, allowing fixed points. It preserves label frequencies and expected redirect count exactly. Use the analytic mean, with no chosen permutation. A singleton, a group with only one code or a group with identical actions contributes zero to the timing contrast. Its selected-action and memory contrasts still count. Do not pool across unequal reserves to manufacture overlap.

For a given recipient the only intervention is which code its frozen table reads at this decision. Its evidence, physical proposal, exact budget, world, later policy and actual reserve buffer are identical between reads. Donors can have different histories and absolute switch times. This tests the allocation value of the label in the sampled states. It does not make the underlying paths randomized treatments.

    Primary timing gain = mean over all assigned root-context-checkpoints of (d − p) × D
    Retained evidence contribution = mean over the same denominator of d × I
    Net value of selected redirects = mean over the same denominator of d × D

Use zero contributions where action is unavailable. Never simulate a dead agent. A positive timing gain can coexist with harmful redirects if following would be better everywhere. Require the net-value check as well. Report X, M and F levels conditional on eligibility and the total opportunity rate. Report the same three contrasts separately at each offset and in each branch. The two offsets share histories and overlap in future time. They are paired within root.

**Support guard.** For each code pair separately, count eligible snapshots with either code in a group containing both. Report the share of all assigned root-context-checkpoints and panels represented. Require at least 1% of all assigned positions and at least 64 of 128 panels for each pair before claiming three-way resolution. For each supported pair compare its two frozen actions on those same snapshots, averaging the disagreement indicator over those snapshots. Compute the pooled ratio again within every bootstrap draw. A zero denominator makes that comparison inconclusive. If any pair lacks support, report limited identification and withhold the three-way claim. No recoding, replacement roots, wider bins or extra checkpoints.

As prespecified sensitivity checks repeat the matching with exact tokens instead of token bins, without cap-contact windows, and separately by direction. Recompute groups within each restricted set. Keep zero contributions outside support and report how much support remains. Report a separate descriptive estimate conditional on overlap. These checks cannot replace the primary analysis.

## Does the trajectory track the changing relationship?

The branch is known only to the evaluator. Within the same naturally observed windows log realized stay payoff, probe costs, redirects, clipped energy, current controlled marker, fraction of ordinary choices at the controlled marker and the Stage 11 pre-feedback squared prediction error. Reconstruct the latter offline, without adding a controller input. Compare code frequencies and these measurements between true reversal and sham, by price and checkpoint. Report deaths and exhausted budgets as separate categories. Classify a prefix as dead first, then out of tokens, then incomplete, then eligible. If a debit kills an agent on the scored attempt, that attempt was eligible at its start. Compare T and N and tabulate sign changes after adding back surcharge on identical T histories.

A declining balance can result from expenses, noise, poor command interpretation or a changed mapping. An excess of deterioration after reversal is an association. It cannot establish an internal representation of environmental change. Report the share of eligible windows in which at least one ordinary command was executed. With no ordinary choices, mark that controlled-site fraction unavailable. Report stable windows split by whether the two six-bout changes have opposite signs. A cap-saturated path and a low-volatility path deserve separate description. Compare free marker preference and balanced matched stay/leave accuracy at acquisition and bouts 64, 256, 1,024 and 4,096 as in Stage 14. Report survivors’ scores and the alive-and-correct fraction separately.

## Decisions fixed before collection

All bounds refer to paired two-sided 95% percentile intervals, using unrounded values. Percentage points refer to the relevant horizon. These are decision margins.

| Order | Permitted conclusion | Required checks |
| --- | --- | --- |
| 1 | Correct history improves timing at unchanged reserve | Primary timing gain lower bound above zero. Report its magnitude in points and bouts. A positive value below 0.5 points (1.28 bouts) is small. |
| 2 | All three categories affect action selection | Pass the support guard for every pair. Each pair’s action-disagreement lower bound exceeds 5% of supported snapshots. Report mixed directions. No ordering of redirect rates is required. |
| 3 | The selected exploration pays for itself and retaining evidence helps | Net value of selected redirects and retained evidence contribution both have lower bounds above zero. Score the full cost including lost ordinary opportunities through X versus F. |
| 4 | The replacement improves whole-life viability | For 100 × bouts started alive / 4,096 require T minus B and T minus L lower bounds above +2 pp and T minus G above zero. Two points correspond to 81.92 bouts. Require T minus R and T minus S each above −2 pp for competitiveness. |
| 5 | Benefits generalize without sacrificing the stable branch | Require positive timing gain in both directions and a direction-difference interval wholly within ±5 pp. Require whole-life T minus L above −2 pp separately in sham and true reversal, and true-minus-sham retained switching T minus R above −5 pp. |

Test in order and report every row. Later conclusions are exploratory after an earlier failure. The overall claim requires all rows. A lower bound at or below the threshold cannot pass. An upper bound at or below it misses. Crossing it is inconclusive. Equivalence requires the entire interval inside the band. Report support failures as insufficient overlap, separately from measured absence of benefit. Report T minus N and T minus Y without using them to rescue the primary result. Do not infer timing superiority from accuracy, raw action flips, fewer expenditures or survivor-only comparisons.

For each arm report survival curves, end survival, average reserve over the full horizon with zeros after death, lifetime, pre-pulse versus settlement deaths, expenditure, payoff, unused slots, first new-site exposure after b, retained switching and interventions per 1,000 living bouts. Use the original strict old preference, completed new-site visit after or at b, strict final new preference and survival. Report never exploring, exhausting tokens, ending before b and ending before each decision checkpoint. Keep all assigned roots in every overall denominator.

## Allocation, reproducibility and audit

- Use 128 independent panels. Assign 256 consecutive practice roots per panel from 300000–332767 and 256 consecutive held-out roots per panel from 340000–372767. No draws or assignments before approval. Training balances eight copies of the 32 Stage 14 cells. Each test panel has 64 roots per direction-by-polarity cell. All policies share each panel’s allocation and exogenous draws. Each arm has 262,144 evaluation lives and T has 524,288 assigned diagnostic positions.
- Use disjoint SplitMix64 assignment keys 1500000 + panel for practice and 1600000 + panel for evaluation. Preserve the Stage 14 world, schedule, switch and command stream conventions on the new roots. Pair training randomness by root and bout across learned arms. Validate disjoint seed namespaces, held-out root separation and stage independence on off-sample fixtures before training.
- Average equally across offsets, prices, reserves and branches within panel. Use 10,000 whole-panel bootstrap draws with PCG64 seed 152016 and linear interpolation. Keep every comparison and future together. Perform exact grouping within panel before resampling. For supported-pair ratios sum numerators and denominators across selected panels before division. Use pointwise intervals and the fixed sequence above. At controller standard deviations of 5 and 10 pp the approximate 95% half-widths are 0.87 and 1.73 pp. Real support and precision are unknown. No optional stopping or post-run tuning.
- Archive the approved revision, assignments, table values, action counts, occupancy, paired lives, deaths, schedules, natural diagnostic snapshots, complete 12-step energy ledgers for every eligible diagnostic window, matching keys, support counts, F/X/M outcomes and per-panel estimates. Record every ineligible position and reason. Include full traces for the lowest root in each direction **in every panel**. Shard compressed outputs and check available space before collection. Verify hashes, exact lifetime identities, temporal alignment, all denominators and the ability to regenerate the tables.
- Before training, require fixed state and memory budgets, identical greedy and L behavior on Stage 14 fixtures, identical B/T/N warm-up codes, correct classification at both thresholds, no acquisition leakage, no access to future observations, energy conservation, identical X/M first outcomes, unchanged policy and main history after forks, agreement of the labelled copy, and analytic exchange agreement with exhaustive permutations on tiny off-sample groups. Instrument failures stop interpretation. Any scientific change needs renewed approval.

## Approval boundary

The approval covers (1) replacing inputs within the fixed 144-state budget with L, B, T and N comparisons, (2) the 12-bout history and ±12 margins, (3) the equal-reserve assays, exact exchange and F/X/M futures, and (4) the allocation, support requirements and ordered decision rules above. Keep every assigned seed, including every collapse, in the overall denominators. This approval applies to Stage 15 only. Record any scientific amendment for fresh written approval before proceeding.
