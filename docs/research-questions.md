# From contact to viability

[Project overview](../README.md) · [Illustrated guide](understanding-enactivism.md) · [Bittorio](bittorio.md) · [Glossary](glossary.md)

**Can an agent preserve its capacity to discover change?** The project arrived at this question through a series of smaller tests. Each section gives the comparison that matters and the limit it exposed. All numbers below describe these simulations.

## 1. How long should an agent stay?

**Stages 1–6 · Regulation.** Food arrives late. A trap can damage the agent while it waits. Leaving early cuts exposure to traps and can also abandon food.

We compared the Reactive controller, a damage-sensitive rule called M4 and fixed waiting times under shared noise. Measuring both costs per 100 ticks started alive keeps a short life from looking efficient simply because it ended early.

In the [fresh-seed test](../experiments/06-new-seeds/README.md), no tested timer had lower observed means than M4 on both costs in the timing conditions studied. These were fixed rules. The next question was whether experience could change which action the agent chose before the outcome.

## 2. Does choosing the right site mean understanding its signal?

**Stages 7–9 · Choice and reversal.** In [Stage 7](../experiments/07-active-probing/README.md), active and replay learners chose the informative site on 100.00% and 98.73% of first probes. Their balanced stay-or-leave accuracies were 87.45% and 51.52%. Choosing where to look and knowing what to do there needed separate tests.

[Stage 8](../experiments/08-probe-choice/README.md) scored the site that had been informative in each agent's own history. [Stage 9](../experiments/09-contingency-reversal/README.md) tested whether preference moved when the command–pulse rule moved, using an unchanged branch called sham. With guided experience, active learners switched after reversal and retained the old site in sham. In both studies the replay and direction intervals missed some prespecified bounds. Similar results for A and B still left uncertainty about their equivalence.

Could the agent discover a change if nobody guided its visits?

## 3. What if the learner never looks again?

**Stages 10–11 · Self-directed sampling.** After an unannounced reversal, [Stage 10](../experiments/10-self-directed-reversal/README.md) found that 88.82% of active learners never sampled the new site. Those learners count in the result.

[Stage 11](../experiments/11-revisiting-alternatives/README.md) redirected 64 of 4,096 existing probes. The share meeting the switch criterion after true reversal rose from 0.74% under ordinary choice to 89.25% with surprise and deadline triggers and 89.26% with random timing. A switch required a strict initial preference for the old site, a visit to the new site and a strict final preference for the new one.

[Timing mattered differently across measures](../experiments/11-revisiting-alternatives/NOTES.md). The median first visit came earlier under the surprise schedule. The final switch comparison showed no timing advantage, and passive observers reproduced most switches. That made the contents of the observations worth isolating.

## 4. Which part of the history helps?

**Stages 12–13 · Commands and coverage.** [Stage 12](../experiments/12-command-and-pulse/README.md) held the decision problem fixed and varied the command record. After reversal, the active learner achieved 77.98% balanced accuracy, the shuffled observer 58.09% and the observer without commands 50.00%. A passive copy with the executed commands reproduced the learner exactly. The shuffled result exceeded the chance band, and the active advantage over shuffled history in sham missed its target.

[Stage 13](../experiments/13-command-coverage/NOTES.md) asked whether unequal practice contributed. Allocating 32 scheduled probes to each site improved accuracy on the less practiced command from 68.58% to 84.87% after reversal. Explicitly targeting that command raised it to 86.47%. The additional 1.60 points missed the +5 target. Better coverage helped the sham comparison, but the balanced schedules earned less energy during reversal.

If the learner has to survive on that energy, when should it spend it?

## 5. When is evidence worth its price?

**Stages 14–16 · Finite lives.** The agent could redirect up to 64 probes. Its reserve could reach zero before a pulse or after a payoff. Both kinds of collapse counted.

| Study | Comparison | What the result permits |
| --- | --- | --- |
| [14 · Timing](../experiments/14-exploration-and-viability/NOTES.md) | A learned schedule versus one borrowed from another history and ordinary greedy choice | The learner lived 330.5 bouts longer than the borrowed schedule on average, yet 121.0 fewer than greedy. The first contrast passed. The full timing claim failed. |
| [15 · Trajectory](../experiments/15-reserve-trajectory/NOTES.md) | Correct versus exchanged reserve histories at matched decisions | Recovery and decline could prompt different choices at the same reserve. The primary test found no clear gain from correct timing. |
| [16 · Returns](../experiments/16-exploration-and-environment/NOTES.md) | Correct versus shuffled pairing of actions and returns during a decline | The mean lifetime difference was −0.654 points of the full horizon. Its paired 95% interval of −1.623 to +0.321 missed the +2 target. The ability to distinguish causes remains unresolved. |

A crucial detail emerged in Stage 16. The agent sometimes had no deliberate detour to compare with ordinary actions. An ordinary action can itself change sites. Counting redirects alone cannot tell us whether the agent recently sampled both alternatives.

[Read the Stages 10–14 inspection](../reviews/stages-10-14/README.md) for the checks on implementation, data and interpretation.

## 6. Can the agent keep a comparison available?

**Stage 17 · Recent experience.** The [approved protocol](../experiments/17-preserving-alternative-experience/DESIGN.md) replaced one lifetime exposure input with a recent-visit input. It keeps 144 timing states, two possible actions and the same exploration budget.

Imagine that the last 12 probes visited B once and then A eleven times. Another visit to A would push the final B out of that window. The recent-visit input lets the learner recognize this situation. It remains free to spend a token or let the sample expire.

The primary question concerns ordinary preference 48 bouts after a hidden boundary, before the next pulse. Does the learner switch when the rule changes and retain the old site when it stays the same? The broader claim also requires readiness before the change, survival safeguards and evidence that the recent experience contributed to the response. A timer could keep both sites in the record without using that record well.

[Stage 17](../experiments/17-preserving-alternative-experience/NOTES.md) found a +0.619-point advantage with a paired 95% interval of +0.351 to +0.896. The interval fell below the approved +1 target. The agent was ready more often before the boundary, but its recognition score did not clearly exceed that of a policy tracking only recent redirects. The result leaves the contribution of recent physical experience unresolved.

The [full research record](../README.md#research-record) separates each protocol from the observations collected under it.

## 7. Does switching reveal a change in the world?

If an agent becomes more willing to switch sites, it can switch more often when the world changes and also when everything stays the same. Stage 18 observed both effects and missed the registered sham safeguard. Stage 19 measured the two switch rates separately on those archived assignments. Its exploratory fixed-controller history interaction for the fraction of switches associated with real reversals was +2.834 points [0.948, 4.792] at balanced prevalence. The interactions for discrimination and signed recognition remained inconclusive. [Stage 18 safeguards](../experiments/18-policy-handoff/README.md) · [Stage 19 clarifications](../experiments/19-responsiveness-and-discrimination/CLARIFICATIONS.md)

Stage 20 gives matched copies five opportunities to redirect. The first and last opportunities happen at the same times. Only the intervening gaps change. A copy can decline, reach either physical site through ordinary choice, spend its last token, or die before an opportunity arrives. The difference between real-reversal switching and sham switching counts all those possibilities in the assigned denominator. [Stage 20 design and results](../experiments/20-temporal-organization/README.md)

## 8. When does access to the alternative help?

An agent can receive one observation at the other site and still lack the time, energy or tokens to deliberately return. It can also reach that site again by ordinary choice. Stage 21 separates permission to redirect through the first completed encounter from permission to continue afterward. Comparing copies that share a history through first feedback isolates what later permission changes in that simulation. Survival and repeated visits are outcomes of those decisions. [Stage 21 protocol](../experiments/21-first-contact-and-continued-exploration/DESIGN.md) · [Results and safeguards](../experiments/21-first-contact-and-continued-exploration/README.md)
