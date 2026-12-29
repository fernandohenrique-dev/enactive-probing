# Stage 18 · What changes when another policy takes over?

Switching between cumulative experience (A) and recent experience (H) increased net recognition 48 bouts after the hidden boundary. **The same handoff also made the agent switch too often in a stable world.** Stage 18 passed the primary crossover criterion and failed the next registered safeguard. Later comparisons are exploratory under the approved decision order.

## Registered comparisons

Both copies inherited the same ordinary learner, physical history, reserve and remaining tokens at the handoff. The evaluator replaced the frozen timing controller. In sham, the physical mapping stayed stable. A positive score required a switch specific to a real reversal, including a completed visit and a subsequent preference for the new marker before the assay pulse. Every assigned pair contributed, including deaths and ties. The estimates below use 128 paired training panels and 10,000 common bootstrap draws.

| At +48 bouts | Continue with original | Switch family | Paired gain in points [95% interval] |
|---|---:|---:|---:|
| Prefix built by A | 1.784 | 5.901 | +4.118 [3.419, 4.832] |
| Prefix built by H | 2.531 | 5.725 | +3.194 [2.411, 4.040] |
| Mean crossover gain | | | **+3.656 [3.233, 4.094]** |

| Ordered criterion | Estimate [95% interval], percentage points | Decision |
|---|---:|---|
| 1. Net recognition | +3.656 [3.233, 4.094] | Cleared +1 point, both individual gains cleared zero |
| 2. Positive recognition component | +4.163 [3.688, 4.651] | Cleared zero |
| 2. False switches in sham | **+1.900 [1.609, 2.202]** | Failed the +1 point upper limit. Confirmatory interpretation stops here. |
| 2. Survival at +48 in reversal and sham | −0.227 [−0.393, −0.066] and −0.129 [−0.261, −0.002] | Both lower limits cleared −2 |
| 3. Lifetime in reversal and sham | +2.771 [2.336, 3.212] and −0.640 [−0.944, −0.352] | Both lower limits cleared −2, exploratory |
| 4. Independent cross-family versus independent same-family replacement | +0.023 [−0.450, 0.475] | Missed +1, exploratory |

The physical A→B minus B→A difference for the primary was −0.039 [−0.265, 0.189] points, inside the prespecified ±2 band. The reversal labels refer to physical markers. Each prefix family was tested in both directions.

## What explains the crossover?

Replacing the controller with an independently trained member of its own family improved net recognition by **4.099 points [3.496, 4.748]**. The interval for the extra benefit of replacing it with the other family fell entirely inside ±0.5 points. Together these meet the exploratory criteria for a generic replacement effect. An evaluator applied every handoff. The experiment measures how a change of policy affects the use of experience under that intervention.

Pooled equivalence applies to the equal-weight mean of the two history families. For independent cross-family minus independent same-family replacement, the A-built estimate was **+0.761 [−0.034, +1.545]** points and the H-built estimate was **−0.716 [−1.568, +0.102]**. Both intervals extend beyond the ±0.5-point equivalence band. Within-family equivalence is unresolved. The opposite estimates could cancel in the mean. Establishing a difference between the two effects would require their paired contrast.

**Direct use of inherited observations.** In reversal, original and cross-family readers first disagreed within 48 bouts in 49.32% of A-prefix assignments and 55.81% of H-prefix assignments. The following percentages are conditional on reaching that first disagreement. Excluding pre-handoff observations affected only the exposure lookup.

| Prefix | Original reader changed its action | Incoming reader changed its action | Readers still disagreed after both restrictions |
|---|---:|---:|---:|
| A | 55.93% | 11.77% | 41.28% |
| H | 15.63% | 32.21% | 66.52% |

**Reading the first-disagreement partitions.** Each assignment supplies one change in the paired reversal–sham score. The reversal partition places that whole change in a bucket using the first disagreement in reversal. The sham partition independently places the same change in a bucket using the first disagreement in sham. For A-built histories, each partition totals +4.118 points. The alive-without-disagreement bucket contributes +0.007 points when classified by reversal and +0.613 when classified by sham. The other world can change the paired outcome even when the readers agree throughout the classifying world. Sum buckets within one world only. Adding the two partitions would count each assignment twice.

After 11 completed observations, H's full and restricted exposure bits agreed on every checked lookup. On uninterrupted reversal trajectories, 86.36% of A-prefix assignments and 85.32% of H-prefix assignments reached at least one eligible later lookup. Disagreement persisted after restriction on 14.08% and 32.07% of eligible snapshots respectively. These rates weight snapshots. Each exposure lookup holds the ordinary proposal and the remaining state fixed.

**Magnitude of replacement.** At the common boundary on H-built histories, the independent cross-family replacement disagreed with the original more often than the independent same-family replacement. The differences were +8.09 [3.76, 12.56] and +8.58 [4.23, 12.99] points in the two physical directions. On A-built histories they were +0.98 [−4.11, 5.98] and +1.26 [−3.90, 6.27]. These figures use available boundary snapshots. Assignment-level rates, pre-boundary rates, action directions, tie, support and budget breakdowns are in the interval table.

**Resources, table and timing.** Equalizing starting reserve and tokens reduced the crossover gain by 2.541 points [2.174, 2.925]. The contribution under common resources on pairs with both prefixes alive was 0.733 [0.583, 0.893], below the +1 residual criterion. Changing only the decision table helped in both orders. Changing the exposure input first gave +1.145 [0.920, 1.381], while changing it second gave −0.422 [−0.739, −0.127]. A 12-bout delayed handoff retained a gain of 2.258 [2.001, 2.523]. The early-minus-delayed advantage of 0.271 [0.141, 0.409] fell below the +0.5 timing margin.

In real reversals, per assigned A-built history, the mean number of completed new-marker samples through +48 rose from 3.14 to 8.95 under the cross-family handoff. On H-built histories it rose from 4.48 to 9.05. Stay/leave accuracy among completed redirects rose from 63.53% to 66.67% and from 63.06% to 66.73%, respectively. The opportunity count depends on the policy.

## Evidence and reproduction

The run included 32,768 held-out roots and 131,072 root-and-resource assignments per sequence. The full-life arms followed both reversal and sham through collapse or 4,096 bouts. For example, 94.76% of uninterrupted A lives collapsed by the end in reversal. They remained in the primary denominator.

- [Read-only feasibility assessment of responsiveness and discrimination](FEASIBILITY.md)
- [Approved protocol](DESIGN.md) and [Rust reproduction commands and data dictionary](NOTES.md)
- [All registered and diagnostic intervals](intervals.csv) and [paired panel contributions](panels.csv.gz)
- [Visit and accuracy estimates](visit-intervals.csv) and [their panel contributions](visit-panels.csv.gz)
- [Checksums for the 1,024 external archive shards](data-SHA256SUMS) and [bootstrap draw check](draw-check.txt)

Each shard was decompressed and compared against its raw input. A separate Rust analysis reconstructed the primary from life lengths, first completed visits and frozen assays and matched each panel. Replay from the archived tables reproduced all three checkpoints through +48 for every assigned sequence, including its costs, survival and ordinary decisions. The large raw and compressed archives reside on the project's external drive.
