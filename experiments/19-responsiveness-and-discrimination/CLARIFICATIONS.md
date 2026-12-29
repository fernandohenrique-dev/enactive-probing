# Stage 19 · Exploratory clarifications for review

The frozen Stage 18 measurements and decision order apply throughout. Stage 18 failed its sham safeguard. All contrasts below are retrospective.

## Holding the incoming controller's identity fixed

A′ reads cumulative experience and H′ reads recent experience. Both were trained on the matched second practice schedule. Let cA and cH be the reported arm 3 minus arm 2 contrasts on A-built and H-built histories. On A-built histories those arms are H′ and A′. On H-built histories they are A′ and H′. Thus fixed H′ minus A′ equals cA on A-built histories and −cH on H-built histories. Their equal-weight mean is (cA − cH)/2; the fixed interaction, defined as A-built minus H-built, is cA + cH. For linear measures the interaction is twice the original pooled relative contrast. For Q, the proportion of switches in reversal, compute each history-specific ratio before averaging; pooled switch counts can weight the histories differently.

| H′ minus A′ | Discrimination [95% interval] | Signed score [95% interval] |
|---|---:|---:|
| A-built | +0.817 [+0.051, +1.582] | +0.761 [−0.034, +1.545] |
| H-built | +0.713 [−0.094, +1.559] | +0.716 [−0.102, +1.568] |
| Equal-weight average | +0.765 [+0.112, +1.423] | +0.739 [+0.068, +1.415] |
| A-built effect minus H-built effect | +0.104 [−0.838, +1.005] | +0.046 [−0.900, +0.951] |

All values are points, using the same 10,000 paired whole-panel draws. The positive average supports an exploratory H′ advantage across these histories. The interaction intervals admit meaningful differences in either direction. History-dependent compatibility remains unresolved. The earlier +1.477 signed relative interaction equals twice the fixed mean before rounding. The earlier pooled +0.023 signed relative contrast equals half the fixed interaction. Equivalence at the original margin cannot simply be transferred to the doubled scale.

**Q has a distinct exploratory history interaction.** The H′ minus A′ change in the fraction of switches occurring in reversal was +0.714 points on A-built histories and −2.119 on H-built histories. The direct A-built minus H-built difference was **+2.834 points [0.948, 4.792]** under balanced prevalence. The fixed interactions for discrimination (+0.104 [−0.838, +1.005]) and signed recognition (+0.046 [−0.900, +0.951]) remained inconclusive. Q conditions on a switch and has a policy-dependent denominator. Its interaction concerns the composition of observed switches.

## First completed alternative feedback

Among the 14,230 assignments that moved from neither switching to reversal-only switching, the following counts concern the reversal world. Offset zero is the boundary bout.

| Continuation | A-built observed / assigned | H-built observed / assigned | Pooled observations contributing a latency | Total offset / observed | Mean latency |
|---|---:|---:|---:|---:|---:|
| Original | 1,669 / 7,362 | 2,144 / 6,868 | 3,813 / 14,230 | 82,738 / 3,813 | 21.70 bouts |
| Handoff | 7,362 / 7,362 | 6,868 / 6,868 | 14,230 / 14,230 | 46,236 / 14,230 | 3.25 bouts |

The cell is selected on both continuations' eventual outcomes. A handoff switch requires completed new-marker feedback. The 10,417 original continuations with no such feedback by +48 remain in the assignment denominator and have unavailable latency. The difference between these two conditional means is not a paired latency effect.

Across the entire archive, the groups with unequal completed new-marker exposure contributed +5,325 net discrimination events on A-built histories and +4,107 on H-built histories. The equal groups contributed +12 and −2. Thus +9,432 of the pooled +9,442 net gain occurred in the unequal groups, containing 138,049 of 262,144 prefix assignments. Equality requires matching ordinary and redirected new-marker counts separately in both worlds. Exposure and survival are consequences of the policy. This arithmetic locates the observed gain and cannot identify causal mediation.

## Detailed status audit

The prior secondary check used the recorded priority status when building the sparse cross-tab. The revised Rust auditor independently derives all eight categories from boundary availability, initial preference, lifetime and death, first alternative-feedback time, and final preference. It checks endpoint survival against reserve and feedback occurrence against visit counts. The archived status serves as the comparison value only.

All 2,097,152 statuses agreed exactly. Counts in protocol order were 222,752 boundary deaths, 64 initial ties, 54,296 initially strict new, 222,959 initially strict old then dead, 862,344 eligible with no completed alternative visit, 640,272 exposed strict old, 11 exposed ties and 94,454 qualifying switches. The rebuilt sparse status, 4 × 4 switch and 3 × 3 score tables matched. The conditional interval and panel files reproduced byte for byte.

The external review directory contains the complete fixed-controller contrasts for R, S, U, D, Q and signed score, plus the independent audit log, under `clarifications/`.
