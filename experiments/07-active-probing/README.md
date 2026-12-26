# Stage 7 · Learning where to probe

## Design set before the run

- Pair acquisition seeds 4000–4511 with fresh transfer seeds 5000–5511 by index. Each pair has its own marker assignment and pulse convention. Keep that learned convention across phases, but regenerate the trial outcomes and move both sites to cells absent from acquisition. Test the agents with frozen learners, for 64 bouts per seed. The seed pair is the unit of inference.
- Each site is equally attractive and equally costly to reach and probe. Both have the same balanced prior probability of food. One arbitrary marker identifies a site where a left or right probe emits a binary pulse whose interpretation depends on the probe direction. The pulse flips with probability 1/8. At the other marker the pulse is independent of bait type and action. Probe cost is 2 energy units. Committing yields +12 for food or −12 for a trap at tick 8. Leaving yields zero beyond the probe cost. The scored decision occurs at tick 6, before the feedback.
- Use two identical tabular learners. Acquisition uses eight shuffled blocks of 32 guided exposures balanced over marker, latent bait type, donor direction, replay direction, and sham pulse. Both arms receive the same marker, pulse, energy cost, payout, order, and forced outcome exposure. The active arm's exploratory probe command drives its pulse. The replay arm issues its own balanced exploratory command and receives the donor response regardless of that command. Acquisition deliberately holds site exposure and outcome feedback fixed. The experiments measure agency in the probe–response link, followed by free choice in transfer.
- Both learners estimate the conditional stay value from observed payout by marker, own direction, and pulse, with a symmetric one-food/one-trap prior. They estimate pulse frequencies with an add-one prior. At transfer, each freely chooses the site and direction with the greatest estimated value of probing then staying or leaving. The unchanged M4 controller steers toward an equal-strength cue and sees the probe cost before making its usual movement decision. In the absence of a probe-direction rule, M4 uses the seed's shared tie direction. This is a reference for decisions before the delayed outcome, without assessment of M4's subsequent disengagement.
- Primary outcome: first-probe share at the informative marker, active minus replay paired within seed and active versus a 50% reference. Mechanism check: balanced pre-outcome decision accuracy, averaging stay on food and leave on traps. Also report both components, net energy after probe cost, and the M4 reference. Both markers occur on both sides and both latent bait types are balanced over transfer bouts. The learner's table uses marker, probe direction, and pulse as inputs. Relocation tests whether the learned preference transfers to new positions with familiar marker conventions.
- Use equal weight per seed and 10,000 paired seed bootstrap resamples, reused across outcomes, with analysis seed 72047 and pointwise 95% percentile intervals. The design supports a claim about learning an action-dependent opportunity to get information in this task.

## Transfer results

| Outcome | Active | Yoked replay | M4 | Active − replay (95% interval) | Active − M4 (95% interval) |
| --- | ---: | ---: | ---: | ---: | ---: |
| First probe at informative site (%) | 100.00 | 98.73 | 50.00 | +1.27 (+0.63 to +1.99) | +50.00 (+50.00 to +50.00) |
| Balanced stay-or-leave accuracy (%) | 87.45 | 51.52 | 50.00 | +35.92 (+32.70 to +39.10) | +37.45 (+37.09 to +37.80) |
| Stay given food (%) | 87.38 | 50.38 | 100.00 | +36.99 (+33.74 to +40.18) | -12.62 (-13.13 to -12.12) |
| Leave given trap (%) | 87.51 | 52.66 | 0.00 | +34.85 (+31.51 to +38.15) | +87.51 (+87.02 to +88.01) |
| Net energy per bout | 2.49 | -1.82 | -2.00 | +4.31 (+3.92 to +4.69) | +4.49 (+4.45 to +4.54) |

Active versus the 50% first-probe reference: **+50.00 (+50.00 to +50.00) percentage points**.

Percentage differences are in percentage points. Net energy includes the 2-unit probe cost.

The transfer data contain 32,768 bouts per arm. The paired Stage 6 output also reproduced byte for byte.

## Interpretation

The two learners transferred a strong preference for the informative marker to new locations. The active arm's first-probe advantage over replay was 1.27 percentage points. Site preference by itself gives little separation between the two histories. A post-run code check found that the balanced sham exposures always put replay's estimated value of that probe at exactly its cost. Finite noisy samples at the informative marker can give replay an apparently useful pulse/action estimate, because the choice rule counts positive estimated gains after probing. Replay's high site-choice rate therefore needs to be read alongside its near-chance decisions.

The main separation was the use of the pulse before the payout. Active learning exceeded replay by 35.92 percentage points in balanced stay-or-leave accuracy, and its net energy was positive after the probe cost. The same sensor observations and payouts during acquisition produced markedly different transfer decisions when the learner's own command drove the pulse. M4 stayed in every bout at the scored decision point. That reference isolates what M4 does before the outcome arrives.

Acquisition used guided exploration with equal exposure and outcome feedback. Transfer preserved the learned marker conventions and changed the locations and bait realizations. The result supports acquisition and use of an action-conditioned distinction in this task. Spatial invariance is built into the learner's marker-based representation.

[Transfer trials by seed, bout, and arm](trials.csv).
