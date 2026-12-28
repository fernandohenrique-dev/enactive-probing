# Stage 17 · Can the agent keep an alternative available for comparison?

**Approved v1.0 · Written approval recorded on 2026-12-27 before implementation or collection.** The project owner approved the design introduced in 0801b75, including all four decisions below, and authorized implementation and execution of Stage 17. Keep exactly 144 timing states and retain every assigned seed in the denominator, including all collapses. This approval covers Stage 17 only. Scientific changes require renewed written approval.

## The question

Can an agent learn, from the same survival reward, to revisit an alternative **before** an unannounced change, use the resulting experience to respond differently to reversal and sham, and preserve its viability?

The approved primary comparison is **H versus A on recognition 48 bouts after the hidden boundary**, paired within the same starting histories. Success also requires evidence of preparation before the boundary and non-inferior lifetime, including in sham. An intervention on the recent record checks whether that experience contributed to the response. The [decision table](#7-decision-rules) separates these claims.

### Why this follows Stage 16

[Stage 16](../16-exploration-and-environment/NOTES.md) found 63,576 complete windows in which decline tracked the mapping under both schedules. In 58,247 of these, the agent had followed its ordinary proposal throughout. The sensor returned neutral in 59,020. These were **post-boundary, selected windows**. They do not establish that both physical sites went unsampled, that the agent lacked a comparison before the change, or that another probe would have helped. An ordinary choice can itself move to the other site.

The primary A minus P lifetime estimate was −0.654 points [−1.623, +0.321]. Retaining evidence after a redirect helped in an exploratory comparison, while taking the redirect had negative estimated net value. A gained 3.024 lifetime points over greedy in reversal and lost 4.906 in sham. More sampling alone is a poor criterion for progress.

The question draws on the discussion of Bittorio, recurrent action and viability in *The Embodied Mind* (Varela, Thompson and Rosch, revised edition, pp. 156, 173 and 205–206), as developed in the [Stage 14 rationale](../14-exploration-and-viability/DESIGN.md). Can the agent's earlier conduct help maintain the conditions for a later distinction? Here “recognition” means a change-specific shift of ordinary choice before the next pulse. The simulator supplies the measurement of recency and the objective. A successful study could establish functional use of recent experience in this arena. Biological autonomy, explicit causal reasoning and a self-generated objective remain open.

## 1. Replace one bit, keep 144 states

Keep the [Stage 16 action–return sensor](../16-exploration-and-environment/DESIGN.md) intact. Replace the binary lifetime exposure input to the timing table. The new bit reports whether experience at the other physical site would still be recent after following the proposal.

| Timing coordinate | A · Stage 16 reference | H · Recent alternative | Levels |
| --- | --- | --- | ---: |
| Current reserve | 1–32, 33–64, 65–128, 129–256 | Same | 4 |
| Posted redirect price | 0 or 4 | Same | 2 |
| Alternative exposure | Fewer than 8 or at least 8 cumulative visits at the site opposite the current proposal | Absent or present at that site in the 11 most recent completed challenge probes | 2 |
| History of returns | Redirects lower, neutral, ordinary lower | Same | 3 |
| Tokens left | 0, 1–16, 17–64 | Same | 3 |

**4 × 2 × 2 × 3 × 3 = 144 rows** per trained arm, two actions, 288 state–action values and 288 update counts. Keep the same ordinary command–pulse learner and labelled audit copy. Store the executed physical marker as one bit inside each existing event slot. Keep the current buffer length, slot size and 12-event window. No second history, persistent age counter, new decision head, exploration reward, forced refresh, additional training or additional token. There is a representational trade-off. H acquires physical recency information and relinquishes the coarse lifetime exposure input. The ordinary learner still has its accumulated evidence.

**Exact timing.** At decision t, first obtain the ordinary marker and command from past evidence and the current pre-indexed ties. The alternative is the other physical marker, regardless of screen position and which marker was originally informative. H reads 1 if it observed feedback at that alternative in bouts max(1,t−11) through t−1 and 0 otherwise. At t = 1 the set is empty. Store the marker actually probed, including on an ordinary change of mind. A physical visit and a redirect flag are different observations. Use only completed challenge observations, including leaves. No acquisition entries in this ring. The full 12-bout return code remains neutral through decision 12. Missing history and reasons for a neutral code are audit fields only.

**Why eleven?** Suppose the last 12 probes were B followed by eleven A probes and the proposal is A. The pair is still present just before the decision. Following A now would remove the last B from the next window. The new bit is already zero. If B were one bout more recent it would still be one. If the proposal turns to B, recompute the alternative relative to that proposal. Neither value forces a redirect. Learning may favor spending, waiting or allowing the comparison to lapse.

The return coordinate still uses actual clipped change over the preceding 12 completed bouts. In a decline of at least 12 units, compare redirect mean settlement less the surcharge with ordinary mean settlement using integer cross products. With no decline, an incomplete window, a missing action type or a tie, use neutral. Read no current pulse, payoff, hidden branch, boundary, clock, polarity or evaluator label.

## 2. Comparators and the source of learning

| Arm | Policy | What it tests |
| --- | --- | --- |
| H | Learn with the physical recency bit | Proposed policy |
| A | Retrain Stage 16 A on the same fresh assignments | Main comparison against cumulative exposure |
| D | Learn with the bit indicating any redirect in the preceding 11 challenge probes, independent of physical site | Is knowing when the agent last intervened sufficient? |
| H1 | Deploy the frozen H table with its recency input always set to present | Does deployment depend on the missing-experience signal? |
| K | Redirect whenever H's bit is zero and a token remains, otherwise follow | Mechanical maintenance using the identical sensor |
| Y | Exchange the frozen H schedule between paired roots as specified below | Does timing fit the recipient's own history? |
| G | Always follow | Viability under ordinary behavior |
| R | One random opposite-site slot in each 64-bout window | Limited random exploration at the inherited maximum budget |

Only H, A and D train. H1 uses a read-only view of H. K is a deliberately rigid control and may exhaust its budget. Retain M4 as a historical reference. Do not place any control's action rule in H's training. Correct correspondence remains available to H, A and D throughout.

**Schedule exchange.** Pair adjacent held-out roots in ascending order within panel, physical direction and polarity. For each starting reserve and price, exchange the two H **sham** schedules reciprocally. Give each recipient that same donated sequence of absolute challenge slots in its reversal and sham branches. This prevents a donor's response to a reversal from announcing a change to the recipient. Redirect relative to the recipient's own proposal using its command draws. Donor death ends its schedule. Recipient death censors later slots. Archive planned and realized slots, differences before b, unused slots and charges. Y preserves the paired set of planned sham schedules. It cannot guarantee identical realized doses or boundary-relative timing. Report these differences. The within-state tests below address timing without changing the recipient's budget at the lookup.

**Evidence of learning.** Save epochs 0, 64 and 256. Epoch 256 alone is confirmatory. At zero, equal values always follow. On the pre-boundary snapshots from H's epoch-256 evaluation, read both bit values through all three saved tables without executing or updating. Record both flip directions, Q gaps, ties, unseen rows and counts. A rule that simply changes the bit’s value cannot by itself change an untrained table.

## 3. Same environment, fresh panels

- Inherit the [shared physical transition](../../src/probing/discovery/revisit/pulse/viability.rs), 512 protected ordinary acquisition bouts and 4,096 finite-reserve challenge bouts. Keep the old physical marker, both polarities, existing layouts, shadow channel, fair bait, noise 1/8, decision tick 6 and feedback tick 8. Start once at 64 or 192, cap 256. Debit 2 plus 0 or 4 when redirecting, then settle +12 or −12 on a stay, zero on a leave. Death at debit prevents feedback. Count the fatal attempt. No reset, replenishment or revival.
- Every test root supplies reversal and sham for each reserve × price setting. Draw the silent boundary b uniformly on bouts 1–256 using the inherited convention. Reversal moves control to the other physical marker starting at b. Sham keeps the old mapping. Share pre-indexed scenes, noise, ties, site commands and training exploration by root and bout. For every arm require exact identity between paired branches through b−1, including death, evidence, recent history, reserve and tokens. Never feed b to the policy.
- Keep zero to 64 discretionary redirects. The action is follow or redirect to the opposite site with its pre-indexed fair command. Preserve zero initialization, the Stage 14 update, step size n^(−0.6), discount 0.995, training exploration 0.10, reward one for a bout ending alive and zero for collapse. Only table values and counts persist across practice lives. Freeze timing on transfer, continue ordinary learning within each life and follow on ties.
- Reserve **128 panels** of 256 new practice roots each, 500000–532767, and 256 new held-out roots each, 540000–572767. Within panel use eight copies of every one of the 32 practice cells and 64 test roots per physical direction × polarity cell. Use SplitMix64 assignment keys 1900000 + panel and 2000000 + panel. Balance 16,384 test roots per direction. Verify namespace separation before any collection after approval.
- There are **131,072 assigned root × reserve × price prefixes** per arm, each with two branches, hence **262,144 lives**. The four settings share a root. All arms share the same allocations. Keep all assignments, including early collapse, no learned preference, zero redirects, exhausted tokens and missing comparisons. No conditional replacement or extra samples.

## 4. Was a comparison maintained before change?

Use the untouched state **immediately before decision b**, before any changed pulse, payment or observation. Count the prefix once. Its reversal and sham copies must agree. Use the last 12 completed challenge bouts only. A full window first exists at b = 13. An earlier boundary contributes zero readiness and stays in the denominator.

**Readiness** is 1 if the agent is alive, holds a token, has a complete window, and that window contains both physical markers **and** both follow and redirect actions. Otherwise it is 0. This tests availability of the two kinds of evidence needed for the current architecture plus capacity to act. It does not require a decline, an informative payoff, a correct command or a non-neutral sensor reading. Separately report each component and the full physical-coverage × action-coverage cross-tabulation. Two ordinary probes can visit different sites. A follow and a redirect can reach the same site.

Record dead, exhausted, incomplete and full in this precedence order. Within full windows report missing marker, missing action type, both missing and both present. Also report coverage regardless of token availability, the number of distinct commands per site, and stricter coverage with at least two observations per site and per action type. For each assigned prefix sum readiness before decisions 1 through b−1 and divide by b−1, counting dead time as zero. Set the share to zero at b = 1. Average these shares with equal prefix weights. Report b in fixed blocks 1–64, 65–128, 129–192 and 193–256 to reveal early bursts followed by exhaustion.

At b+12 and b+48 use exactly the same measurements separately in both branches. At b+12 the entire recent window is post-boundary. Increased coverage there alone could be a reaction. Also report availability of a non-tied Stage 16 return comparison during realized declines, including the reasons for abstention.

## 5. Did the agent recognize a change?

The primary measure uses the existing **ordinary free-choice assay**, with no timing override. At b, b+12, b+48 and b+256, copy the living state immediately before that decision. On the same 32 held-out scenes per root count ordinary choices of the physical marker opposite the original one, before any assay pulse. A strict old preference is fewer than 16 new choices, a strict new preference is more than 16. A tie is neither. Never update the agent, spend a token, alter a draw stream or use the assay for training.

**Primary recognition score at b+48.** For each assigned prefix require a strict old preference immediately before b and both branches alive at the checkpoint. Define a switch in a branch as a completed visit to the physical new marker from b through b+47 followed by strict new preference at the checkpoint. Visiting by redirect alone cannot satisfy the preference test. Apply the visit requirement to the switching branch only.

| Reversal outcome | Sham outcome | Score |
| --- | --- | ---: |
| Switch | Strict old preference | +100 |
| Strict old preference | Switch | −100 |
| All other combinations, including ties, both switching, missing initial preference or either death | | 0 |

Average over all 131,072 assignments. The primary contrast is **score(H) − score(A)** in percentage points. Requiring both branches alive prevents a death in sham from counting as successful recognition. The positive component is 100 times the fraction scoring +100. For the sham false-switch safeguard use 100 times the fraction of all assigned prefixes with a strict pre-b old preference and a sham switch, even if reversal ended in death. Count a dead sham as zero switches and report its death separately. Report the positive and negative components separately, the branch-specific switch rates, sham false switches, visits without preference shifts, changes without a visit, loss of preference, deaths and ties. Also report the comparison on common living support across H and A as a sensitivity only. The primary endpoint combines behavior and survival.

Use the same rule at b+12, b+256 and challenge end, updating the visit interval accordingly. Also report the continuous paired difference in new-site preference out of 32, with zero difference if either life is unavailable. These are secondary and cannot replace b+48. Keep Stage 16 retained switching at the horizon and matched stay/leave accuracy at acquisition and bouts 64, 256, 1,024 and 4,096. Report survivor-only accuracy and alive-and-correct over every assignment separately.

## 6. Was the preserved experience useful?

These interventions are read-only copies. None may change training, the main life, the number of main probes or the denominator. Separate what was acquired before b from exploration triggered after b.

### Did timing preserve a comparison?

On H's pre-b state, when alive with a token and a full window, change only the physical recency bit. Hold the exact reserve, tokens, return code, marker proposal, ordinary evidence and draws fixed. Score **100 × [redirect when absent − redirect when present]** at each epoch. Standardize the three tables on the same snapshots. Use zero for unavailable positions. Report natural bit frequencies, actual redirects when the last alternative is about to expire and the fraction of these redirects that restore readiness after settlement. Report failed attempts and collapse. Require evidence from trained rows. For the supported version give zero unless both actions were sampled during training in each of the two epoch-256 rows. Record overlap by actual bit value and panel. Label bit flips as sensor interventions, since some combinations may be rare.

### What did pre-boundary behavior contribute?

At b fork H and A prefixes into a common continuation using the same frozen A table from that panel for both. Keep each prefix's real reserve, remaining budget, evidence, cumulative visits, last marker and window. The stored marker bit is ignored by A. Do not restore resources or reinitialize learning. Run through b+47 in reversal and sham. A followed by A must reproduce its unmodified life exactly. Score recognition at b+48 using each prefix's factual pre-b preference. The difference between H followed by A and A followed by A measures the combined legacy of earlier behavior, including its costs. Report it alongside the complementary A followed by H and H followed by H. This crossover is evaluator-only. A difference confined to the later policy cannot establish a benefit of preparation.

### Did the recent observation itself contribute?

For every H prefix that was ready and strictly preferred old at b, identify the **latest completed observation of the physical new marker** in the pre-b 12-bout window. The evaluator knows this marker's identity in both branches. Compare the following copies with H's frozen timing table running normally from b through b+47.

| Copy | Intervention immediately before b |
| --- | --- |
| Intact | Preserve all state and reproduce both main branches |
| Recent omitted | Subtract that single observation from its ordinary marker × command × pulse × outcome count and its labelled audit copy |
| Older omitted | Instead subtract the latest earlier observation at the same marker with the same command strictly before the 12-bout window, including acquisition if necessary |

Keep actual spending, past visits, reserve, physical history, timing inputs derived from that history and tokens intact. The ordinary proposal may change after subtraction. Allow all subsequent consequences to develop. Never erase a received payoff from the reserve or the return window. Use the factual pre-b preference for all three scores, and archive any immediate changes in ordinary preference after subtraction. Enforce nonnegative counts and a one-observation difference. Neither omitted copy changes the original life.

Use identical exogenous draws in each copy on both branches. The primary evidence contrast is intact minus recent omitted recognition, counting zero on all other assigned prefixes. Compare older omitted minus recent omitted on prefixes with both records, also zero elsewhere. Report conditional results, missing older controls, identical count cells, early deaths and the number of genuinely distinct removals. Removing identical count cells must give identical futures. The ordinary learner pools counts without timestamps. An older comparison can help locate which **observation** mattered, but cannot show the ordinary table represents the age of an observation. This intervention tests the marginal contribution of one record under H. It cannot establish universal necessity of exploratory experience.

### Costs and opportunity

Use whole-life viability **V = 100 × bouts started alive / 4,096**. One point is 40.96 bouts. Preserve the Stage 16 separation of environment, fee and action as an explanatory audit. At b use H's observed reversal schedule for the next 12 bouts, replaying the binary slots in both mappings with the usual fees, with fees waived and with redirects suppressed. Preserve the [Stage 16 replay and truncation rules](../16-exploration-and-environment/DESIGN.md#4-check-causes-independently-of-the-sensor). Report the ordinary sham minus ordinary reversal contrast, waived minus paid within each mapping, and ordinary minus waived within each mapping. Verify both orders of decomposition, free-price identity and factual replay. Report deaths separately. These are controlled consequences on available schedules. They do not label individual losses automatically.

For each arm archive survival curves, end survival, reserve area with zeros after death, base and actual surcharge spending, settlement, clipping, debit and settlement deaths, available tokens at b and b+48, stranded tokens, no exploration, exhaustion, redirects before and from b, interventions per 1,000 living bouts with pooled and equal-life weights, and time to the first new-site observation after b. A saved token on a collapsed life is unavailable.

## 7. Decision rules

All thresholds below are approved. Use unrounded paired two-sided 95% percentile intervals. “Above” requires the **lower bound** strictly above the margin. An upper bound at or below the margin misses. A crossing is inconclusive. An upper-bound safeguard requires the entire interval below its limit. Equivalence requires both endpoints strictly inside the band. Report insufficient support separately. Each row requires all its checks. Report every row and treat later results as exploratory after the first failure, inconclusive result or support shortfall.

| Order | Permitted conclusion | Approved requirement |
| --- | --- | --- |
| 1 | Earlier change-specific recognition | Primary H minus A score at b+48 above **+1 pp**. Also require the positive component alone to increase above zero and H minus A sham false switches to have upper bound below +1 pp. |
| 2 | Viability preserved relative to the existing policy | V(H) − V(A) above **−2 pp** overall and separately in reversal and sham. H minus A end survival above −2 pp overall. Alive with at least one token at b+48 above −2 pp in each branch. |
| 3 | Learned preparation before any change | Pre-b readiness H minus A above **+5 pp**, H minus H1 above zero, and H minus A positive in the final boundary block 193–256. The supported epoch-256 bit contrast above +5 pp, with the epoch-zero contrast exactly zero. |
| 4 | Earlier conduct and its evidence help | Recognition gain of H followed by A over A followed by A above zero. Intact H minus recent omitted above zero. Require the support rules below. An additional claim of an advantage specific to the recent observation requires older omitted minus recent omitted above zero on the fixed overall denominator. |
| 5 | Personal timing adds value beyond intervention recency and simple schedules | Recognition H minus D, K and Y each above zero. V(H) minus G and R each above −2 pp. Report realized dose differences. These tests cannot isolate identical realized spending. |
| 6 | Generalization | Primary effect positive in A→B and B→A, with their difference interval inside ±5 pp. H minus A retained switching at the horizon above −2 pp. Report both price and starting reserve strata. |

The **central claim** requires rows 1–4. Gains in coverage or recognition on their own cannot substitute for the joint result. Rows 5–6 govern stronger claims of specificity, competitiveness and generalization. The additional older-record claim does not gate row 4. Viability “preserved” means the data exclude a loss of 2 lifetime points (81.92 bouts) against A within the named comparisons. A smaller loss remains possible. Claim improved viability only if the relevant interval is entirely above zero. Always disclose any loss against G, R or in sham.

**Support.** For the bit contrast require each actual bit value among eligible full-window prefixes with both rows sampled on both actions to represent at least 1% of all 131,072 assigned prefixes across at least 64 panels. For recent omission require eligible removals in at least 1% and 64 panels. For the older-record comparison apply the same rule to distinct paired count-cell removals. Record all denominators. Never replace a missing control, widen a window or move the endpoint to obtain support.

**Why these margins?** One recognition point is one additional net discriminating response per hundred assigned prefixes. Five readiness points require a measurable change in the experience available before b. The viability margin carries forward the prior 2-point tolerance. These are approved practical thresholds. Effect sizes remain unknown. If readiness rises without recognition, classify the result as maintenance alone. If recognition rises only after b or survives the pre-b interventions without demonstrable benefit, leave the preparation mechanism unresolved. If recognition improves while a viability safeguard fails, withhold the viability claim. A schedule matching H would weaken the case for personalized timing.

## 8. Inference and audit

Use equal settings within each panel. Compute differences within the same assignments before aggregating. Resample 128 **whole panels** with replacement for 10,000 draws, PCG64 seed 172016 and linearly interpolated percentiles. Use the same draws for all arms, directions, intervention copies, checkpoints and branches. Pool conditional numerators and denominators within each resample. A zero denominator makes the associated conditional interval inconclusive. Keep all zeros in assigned means. Intervals are pointwise within the specified sequence. No adaptive endpoints, optional stopping, best-epoch selection or inference treating bouts as independent. A between-panel standard deviation of 5 pp corresponds to an approximate 0.87-point half-width for a mean contrast. Real precision is unknown.

After written approval, before training, require off-sample checks of state and byte budgets, the Stage 16 A and greedy bridges, acquisition exclusion, physical marker swaps, proposal changes, the exact 11/12 expiration boundary, warm-up, ties, missing actions, and deaths before and on scored attempts. Verify distinct seed namespaces, deterministic draws, no outcome leakage, equality of pre-b branches, no intervention in the ordinary assay and no forced redirects in H. Check the zero table follows, all donor schedules are reciprocally assigned and capped, H/H and A/A reproduce main histories, omission changes exactly the stated counts and the fee audit conserves energy. Instrument failures suspend interpretation. Scientific amendments require renewed written approval.

Archive the approved revision, assignments, table values and counts, occupancy, paired lives, deaths, schedules and censoring, pre-b physical markers and action windows, readiness components, assay choices and ties, intervention identities and outcomes, eligibility reasons, matched supports, panel estimates, full-precision intervals and survival curves. Record full traces on the lowest held-out root in each direction in every panel. Check disk capacity, shard and checksum the archive, independently reconstruct primary scores, audit the sampled traces and reproduce reports. Preserve the closed Stage 16 archive.

## Four approved decisions

1. Trade the cumulative exposure bit for the 11-bout physical alternative indicator, preserving 144 rows, the 12-bout return comparison and the survival reward.
2. Require pre-change preparation and test its contribution with the policy crossover and record omissions. Include the last-redirect, rigid maintenance and schedule-exchange controls.
3. Use the paired b+48 recognition gain above +1 point as primary, with pre-b readiness above +5 points and explicit viability safeguards at −2 points.
4. Use 128 fresh panels and preserve all assignments, including every collapse. Keep timing, thresholds and interpretation rules fixed before implementation.

**Approval record.** The protocol, thresholds, support rules, analysis order and seed ranges were accepted without amendment. Each arm retains all 131,072 assigned prefixes and 262,144 lives. Conditional diagnostics never replace the assigned denominators.
