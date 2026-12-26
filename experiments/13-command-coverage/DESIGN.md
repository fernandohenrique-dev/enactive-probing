# Stage 13 · Can a fixed probe budget improve the less-used command?

**Approved v1.0 · Written authorization recorded before implementation.** The research lead approved Stage 13 with the following binding clarifications.

For each scheduled slot compare the ordinary proposal with the executed pair. Record four mutually exclusive counts per root, branch and policy (marker only, command only, both, neither). Their sum must be 64. S and C execute 32 A and 32 B even when the proposal agrees. All policies pay the same total cost. C may consult only pre-probe cumulative command counts at that physical marker and a fair tie draw, with no accuracy or bait input.

Retain every root and S as the spatial control. The primary paired 95% interval for C minus S on the R-defined minority must lie wholly above +5 pp. Test directional equivalence separately from improvement and monitor majority losses. In addition to the table below, require a replicated R sham shortfall, positive active mean BA change versus R (lower bound above zero), and both H and the active minority gain above +5 pp for sham resolution. Separate active gains from shuffled losses. Apply these safeguards to S as well.

## Research question

With exactly 64 scheduled probes in 4,096 bouts, does directing practice toward the less-used command at each marker improve later decisions with that command? Does it also restore the historical pairing advantage at the original controlled marker in sham, while retaining the ability to find a reversed contingency?

In [Stage 12](../12-command-and-pulse/README.md), matched accuracy on the new marker after reversal was 87.44% for the more sampled command and 68.51% for the less sampled one. At the old marker in sham, 18,057 of 32,768 roots lacked one command and 28,680 lacked a command–pulse cell. The active-minus-shuffled advantage was +4.29 pp [4.19, 4.38], below the +5 pp threshold. Only 0.05% of sham old-site labels changed under permutation. A larger shuffled contrast can arise because shuffling becomes more disruptive. We therefore require an improvement in active performance itself.

Varela, Thompson and Rosch link recurring sensorimotor patterns to perceptually guided action in *The Embodied Mind*, chapter 8, pp. 151–156 and 173. The operational question is whether changing which actions enter a learner's history changes its later ability to use a pulse. This study concerns practiced actions and leaves transfer to an unpracticed action open.

## Three matched continuations per condition

Run the [Stage 12 learner and world](../12-command-and-pulse/DESIGN.md) from empty for 512 ordinary bouts once per root. Save all counts, histories and stream positions. Fork this exact state into each policy under true reversal and sham. Each continuation runs for 4,096 bouts. The original physical marker remains **old**. Its complement remains **new**. Only true reversal moves control to new. No phase cue, memory reset, decay, new reward or change to the ordinary greedy rule. M4 remains historical.

Use the same uniform random offset in each consecutive 64-bout window across all six continuations. In each 128-bout pair of windows, use a fair coin to assign physical A then B or B then A to the two scheduled slots in the last two policies. Each marker therefore receives 32 scheduled probes spread over time, regardless of which marker is informative. Use the Stage 12 fair command draw for the first two policies and to break count ties in the third.

| Policy | Site at each scheduled slot | Command | What the contrast tests |
| --- | --- | --- | --- |
| R · Stage 12 reference | Opposite the ordinary proposed marker | Fair draw | Replicates the previous intervention on fresh roots |
| S · Site-balanced control | Prescheduled A or B | Fair draw | S minus R measures the effect of reallocating site opportunities |
| C · Command balancing | Same prescheduled physical site as S | Command with fewer cumulative visits at that marker just before the probe | C minus S measures the added effect of command targeting |

Count every executed online command at that physical marker, including acquisition, ordinary bouts and earlier scheduled probes. Count both food and trap outcomes and both pulses. Never use success, the current pulse, the latent bait or the evaluator's old/new designation to choose the underused command. At equal counts, record a tie. The target can change as evidence accumulates.

**Budget accounting.** Each policy pays for exactly 4,096 probes, comprising 4,032 ordinary choices and 64 scheduled choices. Each costs 2 energy units. No extra probes or retries. R always changes the proposed site. In S and C the scheduled decision can coincide with the ordinary proposal. Charge that slot once and log it. Report site changes, command-only changes, exact coincidences, count ties, actual command frequencies and the proposed versus executed actions. The budget equalizes scheduled opportunities and total cost. It does not guarantee 64 behavioral changes or 50/50 lifetime command counts. The matched S and C schedules hold scheduled sites fixed. Later ordinary actions may diverge through learning.

Keep the original training cells 16 and 24, fair bait and side draws, shadow command, polarity, 1/8 flip probability, tick 6 decision, tick 8 selected-site feedback and ±12 payoff earned only on staying. Pre-index the same world draws by root, bout and physical site across policies and branches. Share ordinary tie draws, schedule offsets, fair commands and replay draws. Isolate the site-order stream. Keep every continuation through the horizon regardless of energy.

## What counts as the less-used command?

The primary target is the **same physical command across policies**. For each root and marker, rank commands by final cumulative online counts in its R continuation in the relevant branch. Break ties by calling command 0 more sampled, as in Stage 12. Call the other command the reference minority command. Freeze this identity for scoring R, S and C at that marker, including all descriptive checkpoints. Determine it from counts alone, before reading assay outcomes. This is an offline reference to what the original policy underused. The learner never receives this label.

Two checks address ranking effects.

- Repeat the comparison using each policy's own final less-used command, the original Stage 12 definition. Report how often its identity changes from R. Require corroboration on this measure before claiming the remaining underused command improved.
- Also freeze a common ranking at the end of the shared 512-bout acquisition, following the same tie rule. Report results for that ranking, ties, initially unvisited markers and fixed commands 0 and 1. The reference ranking depends on the baseline trajectory. The acquisition ranking is determined before the intervention and can be weakly informative at new.

For each site and root let coverage be the smaller of the two command counts. Report its distribution, the minority fraction of visits (zero for an unvisited site), missing commands, and any missing command–pulse cell. A root with no visits has two missing commands and four empty cells. Summarize acquisition and continuation separately as well as cumulative exposure. Report actual fraction of labels changed by shuffling and roots with no changed labels. These measurements distinguish increased practice from a change in the strength of the permutation.

## Learning controls and read-only tests

Each policy supplies its own donor trace. Maintain active, shuffled-command, exact replay, action-blind and correctly labelled passive histories as in Stage 12. Match location, cost, pulse, signed terminal feedback, timing and order within donor. Exact replay associates observations with an independent fair command. Blind pools commands. The labelled copy receives the actual executed command and must reproduce active counts after every event and all decisions exactly. Any discrepancy invalidates the instrument. Complete passive records can reconstruct this learner.

Shuffle labels within marker and phase, once for shared acquisition and separately on each available continuation prefix. Preserve the observed frequencies. Use the same marker/checkpoint permutation stream across policies and branches, with no future records, exclusions or repeat shuffling. Keep unchanged permutations. Retain continuous counts across the fork and use the original leave rule for a zero-valued or unseen cell.

Freeze at 0, 64, 128, 256, 512, 1,024, 2,048 and 4,096 bouts after acquisition. Checkpoint 0 precedes the change. Disable scheduling and learning during evaluation. Reuse the Stage 12 free-choice assay and its 128 matched probes per snapshot across 32 held-out scenes, two physical markers and both commands. Share scenes, layout, noise and side across all arms. Hold the flip fixed across the tested site's paired bait values. Each command at each marker has 16 food and 16 trap cases. Score first site choice before the pulse and stay or leave after the pulse before payoff. Frozen tests leave histories and online streams untouched.

Report same-pulse and fixed-command pair correctness, inverted lookup, exact replay and blind accuracy as diagnostics. At controlled sites, inversion complements aligned accuracy and blind accuracy is 50% by construction. Treat these as calibration checks. A labelled copy match establishes implementation fidelity. None supplies independent evidence of personal authorship.

## Outcomes and decision rules

Compute balanced accuracy (BA) per root and command as the mean of stay given food and leave given trap, expressed as a percentage. Use the correct command lookup. Let H be active BA minus shuffled BA at the same marker, averaging commands equally as in Stage 12. All comparisons below are paired within root. A difference is in percentage points (pp).

**Primary endpoint.** At new after 4,096 true-reversal bouts, compare active BA for the reference minority command in C minus S. This isolates the incremental benefit of choosing the underused command given identical scheduled site opportunities. C minus R measures the practical improvement over Stage 12. S minus R measures how much site allocation alone contributes. Report all three.

**Key secondary endpoint.** At old after 4,096 sham bouts, test the original H threshold, the change in H versus R and S, and direct active accuracy. Report active and shuffled components separately. Decompose the change in H as the active accuracy change minus the shuffled accuracy change. Keep the originally approved +5 pp threshold.

| Claim | Required two-sided 95% interval checks |
| --- | --- |
| Command targeting improves the reference minority after reversal | Primary C minus S lower bound above +5 pp, C minus R above +5 pp, and C minus S mean coverage gain above zero visits |
| Improvement persists for the currently less-used action | Each policy's own minority BA in C minus S and C minus R both above zero. Report the more-sampled BA and within-policy gap separately |
| Sham limitation resolved under C | Old-site H in C above +5 pp, paired H in C minus R above zero, and active reference-minority BA in C minus R above +5 pp. Require both physical commands under C above 50% |
| Sham benefit attributable to command targeting beyond site allocation | Also require H in C minus S above zero and active sham reference-minority BA in C minus S above +5 pp. Apply the sham resolution rule to S versus R separately |
| Reversal learning retained | Under C, H at new after true reversal above +5 pp. Relative to R require lower bounds above −5 pp for final active new-site free choice in true reversal, old-site free choice in sham, reference majority BA at each controlled site, and reversal-specific retained switching |
| Directional generality | Primary C minus S positive separately in A→B and B→A and interval for their difference wholly inside ±5 pp. Apply the same rule to C minus R sham minority gain and report sham H by direction before generalizing the sham result |

For the switch check use the Stage 11 retained-switch definition (strict initial old preference, online new visit, strict final new preference) and subtract sham rate from true reversal. For both uncontrolled markers require H within ±5 pp for a site-specific interpretation. Report the equivalent retention, coverage and direction checks for S. Report net energy after cost, stay with food and leave trap as secondary outcomes.

Use unrounded bounds. An upper bound at or below a superiority target misses that target. An interval crossing the target is inconclusive. Equivalence requires the full interval inside the margin. Noninferiority uses the lower bound alone. Evaluate the reversal primary first. Report sham separately even if reversal misses, with the joint claim requiring both. All supporting intervals are pointwise.

- If S helps and C adds little, attribute evidence to scheduled site coverage. Claim comparable performance only if the C minus S interval lies wholly within ±5 pp.
- If H clears +5 only because shuffled accuracy drops, report stronger disruption and withhold the claim of improved active competence.
- If minority performance rises while majority performance or discovery deteriorates beyond the margin, report the cost explicitly. A smaller gap alone is insufficient.
- If the reference misses the original limitation on fresh roots because R already clears +5 pp in sham, describe the replication outcome and paired gains. Reserve the term “resolved” for a replicated shortfall (R upper bound at or below +5 pp). If R straddles the threshold, replication is inconclusive.

## Sampling, precision and verification

Use **32,768 fresh independent roots**, 140000–172767 inclusive. Assign 16,384 A→B and 16,384 B→A, each with 8,192 per polarity. Shuffle equal cells with seed 132013. All six continuations and all observers remain paired. Keep every root, including no visits, zero command exposure, failed switches, ties, unchanged permutations and exact proposal matches. Missing or corrupt blocks require deterministic recovery before inference. Never replace a root.

Use 10,000 whole-root bootstrap draws stratified by direction and polarity, equal cell weights, PCG64 seed 132014 and linear percentile interpolation. Preserve every branch, observer and score in a resampled block. With a 100 pp root standard deviation, approximate 95% half-widths are 1.08 pp pooled, 1.53 pp per direction and 2.17 pp for the directional difference. For differences of contrasts the conservative 200 pp bound doubles these widths. These are planning estimates. No optional stopping or tuning after collection.

After approval, verify R against Stage 12, identical checkpoints before branching, cumulative count ordering before each scheduled action, exact window and site budgets, shared random streams, independent replay labels, preserved shuffle marginals, immutable assays, empty-cell scoring, symmetric relabelling and exact copy and blind checks on off-sample fixtures. Archive the signed-off design, code, verification record, per-root command and pulse counts, proposal and execution logs, paired analysis and interval tables, plus complete traces for the lowest 32 roots per direction. Record any deviation and obtain written approval for scientific changes.
