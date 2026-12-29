# Understanding enactivism through five drawings

[Project overview](../README.md) · [Bittorio](bittorio.md) · [Research questions](research-questions.md) · [Glossary](glossary.md)

**What can you find out by moving that you cannot find out by standing still?** Start with a cup, then follow a tiny forager facing a harder version of that question. It has to pay for each look.

## 1. Trace the rim

![A fingertip rests on the near edge of a cup, follows an arc and returns to its starting point.](illustrations/perception-and-action.png)

*Touch one point. Follow the curve. Come back to where you started.*

With your eyes closed, rest your finger on the rim of an empty cup. At one spot you can feel the edge. To follow it you have to keep making small adjustments. Move too far inward or outward and you lose contact. The surface guides the next movement, which in turn gives you another piece of the shape.

This illustrates **perception–action coupling**. In the account of embodied action developed by Francisco Varela, Evan Thompson and Eleanor Rosch, abilities like these depend on the kind of body you have and the patterns of activity you have practiced. A finger can trace a rim. A different body might explore the same object another way.

## 2. Look at the same flower three ways

![A bee lands on a yellow flower, a caterpillar eats its leaf and a person leans in to smell the bloom.](illustrations/different-worlds.png)

*Where would you look for the part of the plant that matters?*

The bee lands at the center of the flower. The caterpillar eats a leaf. A passerby leans in to smell the bloom. If you wanted to predict what each would do next, a description of the plant alone would leave out something important.

**Relevance** depends on the relation between the environment and the particular organism, including what it can do and what keeps it going. A history of recurring interactions can shape which differences guide later activity. This is one way into the idea of **structural coupling**.

The book explores an especially small example called [Bittorio](bittorio.md). Our project asks a narrower question. Can a simulated agent use its history to pick out a difference that helps it act?

## 3. Watch a useful habit become a limitation

![The waves move from the round stone to the triangular stone. The forager keeps probing the round stone.](illustrations/learned-lock-in.png)

*Only the reader sees the waves. They mark the site where the command helps predict the outcome. The agent gets no announcement when that site changes.*

The two stones stand for physical markers A and B. Both can hold food or a trap. Both can return the same pulse. At the informative site, the agent can combine its command with the pulse to decide whether to stay.

Try reading this example under one possible rule.

| Command at the informative site | Pulse | Better bet |
| --- | --- | --- |
| Left | 1 | Stay for food |
| Right | 1 | Leave to avoid a trap |

The pulse is noisy. The same bit supports opposite bets because the command changed. At the other site, knowing your own command gives you no such advantage.

Now imagine a learner that has become very good at using the round site. The environment quietly changes. The learner continues choosing the round site, so it has little opportunity to discover what the triangular site now offers. Each choice influences the evidence available for the next one.

In [Stage 10](../experiments/10-self-directed-reversal/README.md), 88.82% of learners never sampled the alternative after reversal. In [Stage 11](../experiments/11-revisiting-alternatives/NOTES.md), redirecting 64 existing probes restored switching for many learners. Random timing worked about as well as timing based on surprise by the final test. That left a practical question. What would those detours cost?

## 4. Spend the last bit of energy

![With little energy left, the forager pauses between a well-traveled path and a path to the other site.](illustrations/cost-of-knowing.png)

*The footprints show past choices. The battery shows the reserve. The paths illustrate a decision. The simulator charges for probes and redirects, independent of the drawn distances.*

Suppose your reserve is four units. An ordinary probe costs two. A redirect in the expensive condition adds four more. The ordinary probe leaves enough energy to receive a pulse. The redirect exhausts the reserve before the pulse arrives. Even a perfectly informative site cannot help on that attempt.

This is our limited model of **viability**. Once the reserve reaches zero, that life ends. Every lost opportunity counts when we measure the fraction of the challenge lived.

The timing rule in [Stage 15](../experiments/15-reserve-trajectory/NOTES.md) could respond differently to recovery and decline at the same reserve. We could not establish that using the correct history improved timing. In [Stage 16](../experiments/16-exploration-and-environment/NOTES.md), matching returns to exploratory and ordinary actions also failed to establish the required survival gain.

## 5. Keep a comparison available

![Two foragers face the same two sites. One set of tracks loops around a single site. The other reaches both sites.](illustrations/preserving-alternatives.png)

*The two histories stop before a possible change. Which forager will notice it, and what has each spent to get here?*

The left forager may have saved energy. The right one has a recent sample from each site. The tracks alone cannot tell us whether either forager learned something useful. Visiting both sites can even happen through ordinary choices alone.

The [Stage 17 study](../experiments/17-preserving-alternative-experience/DESIGN.md) compared a learner that tracks recent visits with one that uses a lifetime visit threshold. Both kept 144 timing states. The test asked three questions.

1. Does the learner preserve recent experience with both sites and both types of action while it still has a chance to redirect?
2. Does it change its ordinary preference after a real reversal and keep the old preference when the rule stays the same?
3. Can it do this while preserving survival in both situations?

The learner with recent visit information was ready more often. Its recognition advantage was **+0.619 points**, below the required +1. It lived longer on average than the cumulative learner, but the study could not establish that it preserved the opportunity to probe again in both conditions. Removing one recent observation from copies of the learner had no clear effect on recognition.

The [Stage 17 results](../experiments/17-preserving-alternative-experience/NOTES.md) leave an important distinction open. Keeping a comparison available and using it to recognize change are separate achievements.

Stage 20 gives copies of the forager five chances to redirect on different schedules. An ordinary step can still take it to the other site. The experiment asks whether spacing these chances helps the forager change its preference selectively when the world changes. [Temporal organization of exploration opportunities](../experiments/20-temporal-organization/README.md)

## Where the analogy ends

The forager is an illustration of a program. Its body, paths and stones help us picture a choice. Its actual inputs, costs and objective come from the simulator. The experiments can test whether a particular history changes behavior and survival. Biological autonomy, subjective experience and the origin of the agent's own goals remain open.

**Read next** · [How the experiments test each idea](research-questions.md) · [What Bittorio contributes](bittorio.md)

**Book notes** · Francisco J. Varela, Evan Thompson and Eleanor Rosch, *The Embodied Mind: Cognitive Science and Human Experience*, revised edition, MIT Press, chapter 8, pp. 154–156 and 173, and chapter 9, pp. 205–206. The cup, flower and forager scenes are illustrations created for this guide with AI assistance.
