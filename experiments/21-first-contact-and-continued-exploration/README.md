# Stage 21 · First contact and continued exploration

[Approved design](DESIGN.md) · [Numerical results](TABLES.md) · [Allocation and benchmark](ALLOCATION.md) · [Reproduction and record definitions](NOTES.md)

**Permission to keep exploring after the first encounter accounted for the larger improvement in reversal–sham discrimination. No intervention met all safeguards.** Agents switched more often when the environment changed, but also when it stayed the same. Opening continued access increased false alarms beyond the approved limit and shortened average lifetime in unchanged worlds.

## What changed

Each simulation started from a matched history at a hidden environmental boundary. The evaluator could allow the frozen controller's redirect requests at five evenly spaced decisions (E) or at every decision (U) during a 48-decision window. The first letter applies through the first completed feedback at the physical alternative. The second applies from the next decision on the original clock. A visit through ordinary choice also counts. If no contact occurs, the second rule never acts.

The 144-state timing controllers stayed frozen. The ordinary learner kept updating. A switch required a strict preference for the old site at entry, completed feedback at the alternative, and a strict preference for that alternative at +48 before the next pulse. Death or a tie at either assessment earns zero switch credit. A surviving twin can still earn credit. Discrimination subtracts the percentage switching in an unchanged world (sham) from the percentage switching after reversal.

The 128 panels used 32,768 fresh roots. Each arm retained **524,288 paired assignments** across resources, history builders and incoming controllers. All **4,194,304** world continuations counted, including **2,236,197** collapses by challenge end. The primary analysis makes no selection on survival or contact.

## Registered decisions

All differences below are percentage points. Intervals in this section use the same 100,000 paired whole-panel draws and two-sided 99.8333% bounds for the 30 registered comparisons. Decisions use unrounded bounds. [All protected estimates](results/protected.csv) · [Decision record](results/decisions.csv)

1. **Continued permission dominated on average.** Opening initial access improved discrimination by +0.260 [+0.196, +0.331] on average. Opening continued access improved it by +2.666 [+2.340, +2.994]. Their difference, EU − UE, was **+2.406 [+2.094, +2.721]**, clearing the +0.5 margin.
2. **The unrestricted advantage replicated.** UU improved on EE by +2.926 [+2.578, +3.282]. EU alone cleared the +1 improvement criterion. UE alone fell inside the ±1 small-change band. Together with dominance, these results support the prediction that continued permission primarily supports the unrestricted discrimination advantage.
3. **No challenger passed all safeguards.** UE first missed the discrimination criterion. EU and UU each increased reversal switching, then failed the sham criterion. Both also missed the sham lifetime safeguard. All three cleared both +48 survival margins and the reversal lifetime margin.
4. **The practical size of the interaction remains unresolved.** The interaction of +0.403 [+0.298, +0.527] spans the +0.5 threshold. Both continued effects were positive. Responsiveness, the average of the two world switch rates, increased by +2.616 [+2.266, +2.987] for EU and +2.819 [+2.466, +3.188] for UU relative to EE. The UE change of +0.032 [+0.019, +0.045] was practically small.

| Permission opened | Other phase restricted | Other phase unrestricted |
|---|---:|---:|
| Through first contact | UE − EE +0.058 [+0.035, +0.085] | UU − EU +0.461 [+0.347, +0.594] |
| After first contact | EU − EE +2.464 [+2.148, +2.782] | UU − UE +2.868 [+2.527, +3.215] |

| Change from EE | Reversal switching | Sham switching | Sham lifetime as % of horizon |
|---|---:|---:|---:|
| UE | +0.061 [+0.037, +0.087] | +0.002 [−0.002, +0.008] | −0.051 [−0.086, −0.017] |
| EU | +3.848 [+3.364, +4.359] | +1.383 [+1.131, +1.644] | −1.803 [−2.165, −1.467] |
| UU | +4.282 [+3.780, +4.795] | +1.356 [+1.103, +1.620] | −2.051 [−2.435, −1.691] |

The entire EU and UU sham switching intervals exceed +1. Each sham lifetime interval crosses −2, so neither establishes that the loss stayed within the allowed 81.92 bouts. Neither establishes a loss exceeding that margin either. The [complete tables](TABLES.md) include the later checks regardless of the first missed condition.

## What happened between contact and switching

These measurements are secondary. In reversal, opening initial access raised the first-contact count from 197,451 to 227,522 per 524,288 assignments. Yet with later access restricted, the average number of repeats moved only from 1.322 to 1.343 per assignment.

The EE and EU copies shared the same 197,451 reversal contacts. Of these, 196,894 survived the update and 196,717 reached a later live decision. Only 189,015 also had a token left. With later access open, 179,278 assignments received a second encounter, up from 149,069. The mean repeat count rose to 5.564. Ordinary encounters remained possible even without a token.

For EU in reversal, the evaluator scheduled 8,048,733 post-contact opportunities. Agents were alive with a token at 6,043,904 and accepted 3,238,865. Of the accepted redirects, 696,187 targeted the old site, including attempts that could end at debit. Among redirects toward the alternative, 2,537,804 delivered feedback and 4,874 ended at debit. Ordinary choices added 379,434 alternative observations. A redirect and an observation at the alternative measure different events.

In sham, EU raised later token spending from 1.004 to 6.920 per assignment relative to EE. Later energy charges rose from 32.975 to 41.770. Mean reserve at +48 fell from 201.479 to 176.312. At balanced world prevalence, the share of switches occurring in reversal fell from 94.769% to 77.153%. This share would change with the prevalence of genuine reversals.

The [conditional estimates](TABLES.md#secondary-conditional-effects) compare copies within each world and fixed first rule. They use separate supports for first contact and for remaining capacity. The experiment identifies the effects of permission in this simulator. It cannot assign a causal effect to receiving a repeat, separate the contribution of each extra observation, or show that the agent learned to select its own access rule. The evaluator knew when the hidden change could occur.

## Verification record

- The engine checked **2,097,152** within-world comparisons in lockstep through the complete triggering update or longer. Absence (−1, 1,285,229 comparisons) and immediate feedback (0, 500,384) were distinct. Complete physical identity held where required, including 1,864 contacts at offset 47 and all 27,125 contacts leaving zero tokens, of which 4,840 spent the last token at contact. Categories overlap.
- The independent Rust archive reader reconciled all **201,326,592** nominal positions, including **31,425,321** unavailable after death. It checked the assignment, resource and observation ledgers, six assays, switching, paired contrasts, and sampled physical traces for two roots per panel. The engine performed the full internal state comparisons. The archive reader checked the recorded physical and accounting evidence.
- The [manifest](results/manifest.csv) covers 768 compressed streams checked against their original bytes. The separate integer calculation reproduced all 30 protected estimates, both interval levels, the [draw digest](results/draws.sha256) and decision order. Regenerating the protected file and numerical report from the published inputs produced byte-identical files.
- Release tests passed for 55 engine and eight research tests. The optional full replay of the earlier Stage 10–17 archives remained disabled. The Stage 21 archive audit ran in full.

[Panel totals](results/panels.csv) · [Intervals and strata](results/intervals.csv) · [Event counts](results/counts.csv) · [Secondary estimates](results/secondary.csv) · [Secondary panel contributions](results/secondary-panels.csv)

The historical immediate-contact subgroup remains unexamined. [Stage 18](../18-policy-handoff/README.md) retains its failed sham safeguard, [Stage 19](../19-responsiveness-and-discrimination/CLARIFICATIONS.md) remains exploratory, and [Stage 20](../20-temporal-organization/README.md) retains its original comparisons of five-offer schedules.
