# Stage 14 · Can the learner tell when exploration is worth its cost?

**Approved v1.0 · Written authorization recorded before implementation.** The research lead approved the complete Stage 14 design and authorized implementation and execution, including learning across practice episodes followed by frozen timing on unseen lives, a finite reserve with zero to 64 optional redirects, and paired F/X/M interventions. Keep every assigned root in the primary denominator, including all collapses. The only conditional accuracy descriptions are explicitly labelled below.

## Approved question

Test **learned timing under a finite reserve**. Let the agent decide before each pulse whether to follow its ordinary proposal or spend one of at most 64 opportunities revisiting the other marker. It can spend none. Test whether that choice extends life on fresh histories, whether sensing its own reserve contributes, and whether the learner selects moments when trying the alternative actually has better future consequences.

The exploratory action, survival objective, sensory inputs and learning algorithm are supplied. The mapping from experience to timing is learned. Learning what action to invent, discovering a survival objective and biological autonomy remain open.

## Why this follows Stage 13

[Stage 13](../13-command-coverage/NOTES.md) found that scheduling both sites raised minority-command accuracy after reversal from 68.58% to 84.87%. Command targeting added 1.60 points [1.51, 1.69], below the approved +5 target. Yet R earned 7,202.47 energy units during reversal, S earned 5,998.66 and C earned 6,342.14. All paid 8,192 for probes. All reached the horizon by design. Those data cannot tell us which histories would survive depletion.

In *The Embodied Mind* (Varela, Thompson and Rosch, revised edition, pp. 156, 173, 205–206), the Bittorio discussion motivates asking which distinctions matter through a history of interaction. The account of embodied action links repeated sensorimotor patterns to later action. The account of viability asks whether interaction permits the system to continue. Here we operationalize one narrow condition of continuity. At zero reserve the agent loses all future opportunities to perceive, act and learn.

| Question | Test that could give a negative answer |
| --- | --- |
| Does the learner acquire useful timing? | Compare with a schedule drawn from a different history and a policy with no discretionary exploration. |
| Does its own viability matter? | Retrain the same controller without reserve input and vary the reserve in otherwise identical frozen states. |
| Does the price matter? | Change the quoted cost independently of reserve. Compare with a price-blind learner. |
| Does an exploratory probe buy useful evidence? | Compare paired futures with and without retaining that single observation, holding its physical cost and immediate outcome fixed. |
| Is simply preserving energy enough? | Report recovery after reversal and needless interventions in sham, alongside survival. |

## World and energy accounting

Keep the Stage 13 tabular learner, two markers, training positions, two commands, shadow channel, fair bait, polarity, 1/8 noise, decision at tick 6 and signed feedback at tick 8. Staying yields +12 or −12. Leaving yields zero payoff and still reveals the selected outcome if the agent is alive. M4 stays historical.

Each root starts with **512 ordinary acquisition bouts** under the original mapping. This is the same protected history as Stage 13, outside the viability assay. Carry all learner counts and the last 16 prediction errors forward. Assign a finite reserve once at the start of the challenge. This tests survival after acquisition only. Never replenish at the switch, reset learned counts or revive a collapsed trajectory.

Fork the acquired state into the full factorial below. All eight contexts and every policy share pre-indexed world draws, ordinary ties and fair exploratory command draws by root, bout and site. Separate streams govern training exploration, switch time and controls. No outcome-dependent consumption of world draws.

| Factor | Levels |
| --- | --- |
| Mapping | True reversal or unchanged sham |
| Initial reserve | 64 or 192 units, capacity 256 |
| Additional price for redirecting | 0 or 4 units, quoted before action and constant within the challenge |
| Horizon | 4,096 bouts after acquisition |
| Hidden switch | Uniform over bouts 1–256, inclusive, drawn once per root. Sham has the same silent analysis boundary. |

Old always means the initially controlled physical marker. Only true reversal moves control to new at the beginning of the hidden bout. Positions never announce a switch. The controller receives no phase, switch time, absolute bout, remaining horizon, marker identity, latent bait, polarity, correct answer or assay score.

1. At a living bout start, calculate the ordinary greedy marker and command. The controller sees only the state below and chooses **follow** or **redirect**.
2. Follow executes the original proposal. Redirect executes the opposite physical marker with a pre-indexed fair command, consumes one token and replaces the ordinary probe. There is no extra observation. Ordinary greedy changes remain possible even with zero tokens.
3. Deduct 2 units for every attempt plus the quoted surcharge for a redirect. If the balance reaches zero or less, clamp to zero and terminate before the pulse. Count the attempt, token and fatal bout. Record the quoted liability and actual debit separately. No feedback enters the table.
4. Otherwise use the unchanged pulse and stay rule, settle the payoff, and clamp the reserve to [0, 256]. Record spill above capacity, losses below zero and whether collapse occurred at settlement. Terminal feedback is logged. No post-collapse action or learning is permitted.
5. Record zero reserve for each remaining horizon position. A trajectory settling at zero on bout 4,096 has 4,096 bouts started and fails end survival.

At 64 units, 32 base attempts without income exhaust the reserve. At a surcharge of 4, an exploratory attempt costs three ordinary attempts. These are interpretable stress levels proposed before collection. The cap prevents unbounded savings. They may cause floor or ceiling effects. Retain those results without tuning. Equalize the opportunities and price rules. Actual spending is an outcome.

## How timing is learned

Use a separate, small tabular Q learner for the binary decision. Keep the ordinary evidence table and its greedy rule unchanged. There is **no scheduled redirect, alarm threshold, deadline, forced first visit or minimum exploration quota** in the learned test policy. At each living bout with tokens remaining it may redirect. After 64 attempts only follow is available.

Use the following discrete state before querying either action value.

| Observable | Encoding |
| --- | --- |
| Current reserve | 1–32, 33–64, 65–128, 129–256 |
| Quoted surcharge | 0 or 4 |
| Recent prediction error | Mean squared error of the last 16 completed probes, below 0.20 or at least 0.20, using Stage 11 smoothed food predictions made before feedback |
| Evidence at the alternative | Cumulative completed visits to the opposite of the ordinary proposed marker, 0–7, 8–31 or 32+ |
| Tokens left | 0, 1–16 or 17–64 |

The error flag is an input only. No bin prescribes a decision. Use the observed pulse to select the corresponding precomputed food probability. All visits, including acquisition, enter evidence counts. Maintain the error window in chronological order across both sites.

**Learning unit.** Train 128 independent controllers. Each learns from 256 independent practice episodes. Within each episode the same agent acts throughout acquisition and challenge. Between episodes only the timing table and its update counts persist. The world, reserve and evidence table start fresh. This tests a strategy acquired across lifetimes and applied to an unseen life. It does not test whether an untrained individual can learn the strategy within a single lifetime.

Start all action values and visit counts at zero. At training bout t, choose uniformly among feasible actions with probability 0.10, otherwise choose the larger value with ties favoring follow. Use paired random draws across training variants. Give reward 1 for finishing the bout alive and 0 for collapse. No bonus for novelty, accuracy, switching, food or unused tokens. After the transition use

    Q(s,a) ← Q(s,a) + n(s,a)^(-0.6) × [r + 0.995 max Q(s',·) − Q(s,a)]

Here n includes the current update. The future term is zero at death or horizon and considers only feasible actions. A fatal attempt still supplies a terminal update to the training algorithm. The discount favors near-term continuity. The external test measures undiscounted lifetime. Save tables before training and after 64 and 256 episodes. Never choose the best checkpoint.

**Held-out evaluation.** Freeze timing values, disable training randomness and use follow on ties, including entirely unseen states. Continue learning the ordinary command–pulse relation online while alive. During frozen assays neither table changes. For the intermediate curve use a separate read-only evaluation of the 64-episode table without updating it. Only the final table enters primary inference. Report state occupancy, unvisited action values, ties, token exhaustion and the fraction of decisions with both actions sampled in training. The zero-episode controller is exactly the ordinary baseline. Show intermediate learning curves on the same held-out roots only after training and protocol lock.

## Controls

| Arm | Policy and purpose |
| --- | --- |
| L | Full learned timing. |
| G | Ordinary greedy only. Identical to the untrained deterministic timing controller. |
| E | Independently trained with the reserve coordinate removed, same training worlds, rewards and opportunities. Tests the incremental value of directly sensing reserve. |
| P | Independently trained with the price coordinate removed. The environment still debits the actual price. |
| Y | Apply L’s redirect times from a different root under the same trained controller, direction, polarity, reserve, price and mapping branch. Execute against the recipient’s own proposal and own fair command stream. Tests history-specific timing. |
| R | Stage 13 reference with one opposite-site redirect at a random offset in every 64-bout window while alive. Same redirect price. Tests a strong fixed strategy. |
| S | Stage 13 site-balanced schedule with fair commands. Charge the surcharge only for an actual marker change. Report command-only changes separately. This is an ecological benchmark with a different action set. |

Pair adjacent test roots within controller and direction-by-polarity cell, sorted by root. Exchange L schedules reciprocally. A dead donor contributes no further scheduled attempts. The donor transfers only bout indices. It never supplies marker choices, pulses, energy, outcomes or model state. Stop the recipient at its own collapse. Y matches the multiset of **planned** times across roots in each context. Realized counts may differ because survival differs. Record donor and recipient deaths, unused slots, costs and actual attempts. Never impute survival or force equal realized counts. Y is an offline control with access to a completed donor trace. It cannot alone identify the causal effect of timing. The paired interventions below address that limitation.

E and P can infer some information indirectly through previous experience. Interpret their contrasts as the value of direct input. For every arm keep the Stage 12 correctly labelled passive copy as an implementation check for the evidence table. Verify identical counts and frozen decisions on live histories. A passive trace alone has no independent energy trajectory. Do not claim passive survival from a donor’s outcomes.

## Does the chosen moment actually help?

Use an independent **diagnostic fork** to avoid relying on survival-selected comparisons between exploratory and ordinary bouts. For each root run G from acquisition for exactly 32 additional ordinary probes in the same world, with a protected reserve solely for this assay. This supplies a common history even when a live agent would already have collapsed. Keep the true hidden switch time. This assay samples early states and cannot establish the value of every later decision.

At the next decision clone that history into each reserve and price combination with 64 tokens. Change only the specified internal reserve or quote when comparing the frozen L decisions. For each branch and context evaluate three 256-bout futures with identical exogenous draws. Use frozen L timing after the first action and normal online evidence updates throughout except for the specified omission.

- **F** forces follow once.
- **X** forces redirect once.
- **M** executes exactly X’s first action, cost, pulse, stay decision, payoff and token use. Suppress only that observation’s update to the evidence table and the prediction-error window. Subsequent behavior may diverge. If the first move kills X, M dies identically.

Score each future as a percentage of 256 bouts started alive. Let D be X minus F, I be X minus M and d be L’s original binary redirect choice. The learner never sees these alternative futures. Include all states, even when every future survives. At identical histories report paired action flips under reserve and price changes, including both directions. A low balance might make exploration urgent or dangerous. Prescribe neither sign.

For each trained controller and context calculate mean(d × D) minus mean(d) × mean(D) across held-out roots. This is the gain in lifetime percentage points from assigning the same expected number of first redirects to L’s selected histories instead of assigning them independently within that context. Average equally across contexts and controllers. Report mean(d × I) over all states as the contribution of retaining the first exploratory observation. Also report the separate X, M and F means, attempted redirect frequency, and descriptive results conditional on the chosen action. M removes both memory channels, so it cannot identify which channel matters.

## Outcomes, margins and interpretation

**Primary endpoint.** For every root and arm compute 100 × bouts started alive / 4,096. This is normalized restricted mean lifetime after averaging. First take the paired L minus Y difference within each of the eight contexts, then average those differences equally within root. A two-point gain is 81.92 additional bouts on average. This proposed practical margin is specific to survival. Stage 13’s five-point accuracy margin applies only to accuracy and the stated safeguards.

| Claim | Required paired two-sided 95% interval checks, evaluated in order |
| --- | --- |
| Learned timing improves viability | Primary L − Y lower bound above +2 lifetime points and L − G lower bound above zero. Require a positive lower bound for the diagnostic timing gain as well. |
| Direct reserve information contributes | Previous row passes, L − E lower bound above zero and lower bound for the fraction of frozen decisions changed by the reserve intervention above zero. |
| Direct price information contributes | Previous rows pass, L − P lower bound above zero and lower bound for frozen price-induced decision changes above zero. |
| Retaining information contributes | Previous rows pass and mean(d × I) lower bound above zero. A beneficial redirect alone may reflect its immediate payoff. |
| Competitive with fixed exploration | Report L − R and L − S separately. Claim superiority only when both lower bounds exceed zero. Claim noninferiority only when both exceed −2 lifetime points. |

Report all rows regardless of earlier failures. Treat later mechanistic comparisons as exploratory if a preceding gate fails. For broad generality require positive L − Y lower bounds in both directions and the direction difference wholly within ±5 lifetime points. Report true and sham, reserve, price and all eight contexts separately. Withhold a general benefit claim if any context has a confirmed loss greater than five points. For the two interventions compute the percentage of discordant decisions across matched states, averaging over the remaining factors. Report the price-by-reserve interaction in L − Y as (high price minus low price at low reserve) minus the same contrast at high reserve.

An upper bound at or below a superiority target misses it. A crossing interval is inconclusive. Equivalence requires the whole interval inside its margin. If L never redirects or always redirects until exhausted, withhold the selective-timing claim. If survival saturates, report the uninformative contexts and preserve the design. If Y loses but the diagnostic gain fails, report a schedule-level difference with unresolved timing attribution. Energy savings, higher final accuracy or fewer probes alone cannot establish timing success.

**Secondary record.** Report survival to 4,096, survival curves, restricted lifetime in bouts, reserve area divided by horizon, final reserve with zero after death, cumulative payoff, spill, debits, collapse before pulse versus at payoff and interventions per 1,000 bouts started alive. Separate rates pooled by exposure from equal-root means. Report proposal changes in the four Stage 13 categories, time to first revisit, token use, ordinary switches and discovery after the hidden boundary. Separate deaths before the boundary, deaths before discovery, living non-switchers and retained switches.

Freeze at acquisition and continuation bouts 64, 256, 1,024 and 4,096 using Stage 13 free and matched tests with the current mapping. Report survivors’ matched stay/leave accuracy, command coverage, majority and minority using each history’s own counts, and live-and-correct fraction over all roots with death contributing zero. Survivor-only accuracy is descriptive. Never score a dead agent as making an incorrect cognitive decision. A strict preference means more than 16 of 32 free choices. A retained switch requires strict old preference at acquisition, an online new-site visit at or after the boundary and strict final new preference while alive. Report true minus sham with every root in the denominator. Withhold a claim that discovery is preserved if L − R fails a −5 point noninferiority bound on this outcome.

## Sampling and audit

- Training roots 200000–232767. Assign 256 consecutive roots to each of 128 controllers. Within each controller shuffle eight copies of all 32 combinations of direction, polarity, branch, reserve and price using SplitMix64 seeded with 142014 plus controller index. L, E and P use the same allocation. Keep training and test streams separate.
- Test roots 240000–272767. Assign 256 consecutive roots per controller. Shuffle 64 copies of each direction-by-polarity cell within controller using 142015 plus controller index. Each root sees all eight contexts. Total 16,384 A→B and 16,384 B→A. Each controller has 32 reciprocal Y pairs per cell. Practice roots never enter inference.
- Reserve disjoint keyed streams for switch times, command draws, training action randomness and schedules. Fix stream identifiers and verify independence on off-sample fixtures before the first training run. Do not tune from fixtures or test outcomes.
- The independent replication unit is a **trained controller with its entire paired test panel**. Resample 128 such units with replacement for each of 10,000 PCG64 draws, seed 142016. Use equal controller weights and linear percentile intervals. Preserve reciprocal pairs, contexts, controls and diagnostic forks together. Compute nonlinear diagnostic contrasts within controller before resampling. Never treat individual bouts or roots sharing a controller as independent training replicates.
- For planning, controller-level paired standard deviations of 5, 10 or 20 points imply approximate 95% half-widths of 0.87, 1.73 or 3.46 points. These are scenarios, not measured precision. Use a fixed sample with no optional stopping. No root replacement. Recover corrupted records deterministically before interpretation.
- Archive assignments, controller tables and update counts, policies, per-root outcomes, death and energy ledger summaries, compact redirect schedules, diagnostic potential outcomes, paired estimates, validation logs and full traces for the lowest eight test roots per direction. Include all no-visit, no-redirect, exhausted, dead, tied and unseen-state cases. The final timing comparisons use only L, E, P, G, Y, R and S evaluated on the held-out panel. Verify energy conservation including clipping, fatal boundaries, unchanged Stage 13 greedy decisions, synchronized worlds, reciprocal schedules, absence of hidden inputs, exact copy agreement and no mutation from diagnostic forks. Any failed instrument check blocks interpretation.

## Approval boundary

The timing policy learns across practice episodes and freezes on unseen lives. The evidence table continues learning within each life. Learning the timing rule entirely within a single life remains a separate question.

## Execution conventions fixed before training

Use Stage 13 world and assay draws, random offsets and balanced site order. Key additional SplitMix64 streams by root XOR 0x1401000000000000 (boundary), 0x1402000000000000 (two site command bits per bout) and 0x1403000000000000 (paired training decisions). Encode context as four times sham plus twice high reserve plus high price. Assign training cell as eight times (twice old marker plus polarity) plus context. A revisit is a completed probe at new at or after the boundary. Record ordinary physical marker changes between successive completed probes when the current choice is ordinary. Treat death after a revisit separately from death before one. Use a common per-site fair command on all redirects, including R and S. S spends one scheduled slot even when both components match. Charge the surcharge only for changing marker. The diagnostic starts on bout 33 and uses the original world clock through bout 288.
