# Stage 8 · Does probe choice follow the history of control?

**Status** · Draft v0.1, awaiting approval. This document proposes a design. Stage 8 implementation and data collection begin after the approved design is recorded.

## Why this is the next question

In *The Embodied Mind*, Varela, Thompson, and Rosch use Bittorio to illustrate how a distinction can become significant through the dynamics of a system coupled to its surroundings. Their discussion of embodied action connects repeated perception and action to distinctions the system can use. Their account of viability goes further, tying those histories to the continuing integrity of the system. Stage 8 isolates one question about repeated coupling and subsequent action selection. It uses the perspective of an external observer scoring a functional distinction. See Chapter 8, pp. 151–156 and 172–173, and Chapter 9, pp. 200–206, in the revised MIT Press edition.

Stage 6 established what a fixed controller could do with accumulated loss. Stage 7 found a large active-learning advantage in interpreting a pulse before feedback (87.45% versus 51.52% balanced stay-or-leave accuracy). Its primary measure separated the arms by only 1.27 percentage points (100.00% versus 98.73% first probes at the informative site). The Stage 7 audit found an asymmetry in acquisition. The sham histories balanced all conditional payouts exactly, while the noisy informative histories could lead replay to estimate a spurious benefit. The project needs a control with comparable sampling variability at both markers. [Stage 7 design, data, and audit](../07-active-probing/README.md)

## Questions from the theory and our results

| Question | Where we can test it |
| --- | --- |
| Does a history of controlling a response change where the agent chooses to probe? | Stage 8 primary comparison. Swap which marker is controllable in matched acquisition histories, then score a frozen first choice before any pulse. |
| Does changing probe location improve what the agent can do with the pulse? | Stage 8 mechanism check. Score whether it stays with food or leaves a trap before either energy outcome arrives. |
| Will an agent revise its choice after the contingency reverses within its own lifetime? | A later design. This stage compares separate acquisition histories with mirrored marker roles. |
| Does relevance change when viability changes, or when the agent's past actions change future opportunities? | Later designs. The current stage holds the probe budget and payoffs fixed. It leaves state-dependent costs and persistent changes to the environment for separate tests. |

## Proposed protocol

1. **Keep the Stage 7 task and learner.** Give each agent one probe per transfer bout, make both sites equally attractive and equally costly to reach, and keep the 50% food prior at each site. Use the same tabular inputs (marker, own direction, pulse), value estimates, and decision rule. A probe costs 2 energy units. Stay or leave is scored at tick 6. A stay produces +12 units for food or −12 for a trap at tick 8. Leaving incurs only the probe cost. Use the existing M4 reference with the same pre-outcome scoring window.

2. **Use two equally noisy response generators.** At the controllable site, the pulse is determined by the hidden bait type, the active agent's probe direction, a seed-specific polarity, and a random bit flip with probability 1/8. The pulse at the other site uses the same rule with an unobserved, independent shadow direction of equal probability, in place of the agent's direction. This gives the two sites the same payout and pulse distributions in expectation when the agent's direction is ignored. Both receive the same kind of finite random variation. Audit the exact balanced schedules and use paired streams of flip and shadow draws across the two mirrored histories. The shadow and replay commands are independent of the agent's issued command, conditional on the balanced schedule.

3. **Mirror the histories within each seed pair.** Train fresh copies with marker A controllable in one history and marker B controllable in the other. Give each history 256 guided exposures, 128 per marker, with balanced marker, bait type, donor direction, and replay direction. Randomize order. Within each history, run an active learner and a yoked learner. Replay receives the same marker, pulse, payout, exposure order, duration, and modeled cost as its donor, while its recorded probe command is independent of the donor's command. M4 supplies a descriptive reference. Use common test scenarios for active, replay, and M4 within a history.

4. **Freeze both learners and transfer.** Use 512 acquisition seeds, 6000–6511, paired by index with 512 transfer seeds, 7000–7511. In each mirrored history, run 64 transfer bouts at site pairs drawn from cells (6, 14), (12, 20), (22, 30), and (28, 36), with the agent starting midway. Acquisition uses cells 16 and 24. Counterbalance marker position and latent food assignments. Both histories use the same placements, assignments, noise draws, and tie-breaking draws before each choice. Match the test contingency to the acquisition history. Before the first probe, the two histories present the same observable test scene. Log the first site choice before emitting the pulse and log stay or leave before the energy outcome. The marker identities and coding convention carry forward to transfer.

## Scoring and decision rules for approval

- **Primary contrast.** Within each seed pair, average the first-probe share at the controllable marker across the two mirrored histories for each arm. Subtract yoked replay from active learning. Report the active and replay shares against 50% as well. Also show the raw preference for marker A under each mirrored history so a fixed attraction to A is visible.
- **Proposed positive criterion.** The paired 95% interval for the active-minus-replay difference lies wholly above **+5 percentage points**, and the active first-probe interval lies above **50%**. For the strong interpretation that choice follows the history of control, also require the replay interval to fit inside a prespecified **45–55%** band. A failed replay check calls for an audit of the acquisition symmetry and limits the interpretation. Keep the failed check and all results in the record.
- **Mechanism check.** Report paired balanced stay-or-leave accuracy (mean of stay on food and leave on traps) at the pre-outcome decision. Require the active-minus-replay interval to lie above zero to claim that the acquired probe preference translates to better use of the response. Report net energy after the probe cost and M4 outcomes as descriptive measures. If accuracy improves and site choice does not, retain the narrower Stage 7 interpretation. If site choice improves and decision accuracy does not, report the preference result on its own.
- **Inference.** Use equal weight per acquisition–transfer seed pair. Use 10,000 paired seed bootstrap resamples with analysis seed 72048 and percentile 95% intervals. Resample the mirrored histories together with all arms and outcomes. State that these are pointwise intervals. Report the full counts and all seed rows, including ties. Freeze the sample, rules, and interpretation criteria before the run.

## Verification and records

After approval, save the approved design revision before implementing the instrument. Verify the shared replay records, time and cost matching, position relocation, seed separation, and the order of probe, decision, and feedback. Check the generator analytically and with deterministic fixtures. Conditional on an agent's own direction and the bait outcome, only the controllable location should have a diagnostic pulse. Marginal pulse probabilities should agree by design. Fixture checks use separate seeds and stay outside the analysis sample. Verify that the archived Stage 7 and Stage 6 outputs still reproduce.

Keep the approved protocol, acquisition/yoke audit, trial-level transfer CSV, paired statistics, and interpretation beside this design. Record implementation or protocol deviations before examining confirmatory results. Report any later analyses as exploratory. This stage can support learning where an action provides useful information under the tested conditions. The task holds the energy budget, marker vocabulary, and broad organization of the agent fixed.

**Source** · Francisco J. Varela, Evan Thompson, and Eleanor Rosch, *The Embodied Mind: Cognitive Science and Human Experience*, revised edition, MIT Press, chapters 8 and 9.
