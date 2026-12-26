# Research inspection · Stages 10–14

**Reviewed revision `62ce1c8`.** Preserve the five studies and their negative results. The archive supports a question about reserve history. It does not establish that a missing history signal caused the Stage 14 failure. Keep the current learner as the baseline. Stage 15 has no approved design, implementation or run.

## What survives inspection

Intervals below are the original paired 95% intervals. Differences are in percentage points (pp). Each row addresses a different endpoint. These numbers do not form a single performance curve.

| Study | Evidence worth carrying forward | Limit on the claim |
| --- | --- | --- |
| [10 · Self-directed reversal](../../experiments/10-self-directed-reversal/README.md) | 29,104 of 32,768 learners never visited the alternative after reversal. Only 257 met the retained switch definition. | The +6.02 pp preference contrast included a 5.28-point decline in sham. Active minus replay was −26.35 [−26.83, −25.88]. Only three active switches lacked a corresponding pattern in both passive controls. A positive branch difference alone is weak evidence of discovery. |
| [11 · Revisiting](../../experiments/11-revisiting-alternatives/README.md) | At 64 redirects, surprise plus deadline increased reversal-specific switching over baseline by 88.50 [88.15, 88.85]. Random timing helped too. | Surprise minus random was −0.02 [−0.05, 0.01]. Timing superiority and passive attribution failed. Near-ceiling final choice can obscure differences in latency. Neither schedule learned its trigger. |
| [12 · Command and pulse](../../experiments/12-command-and-pulse/NOTES.md) | Correct historical pairing gained 19.89 [19.71, 20.06] over shuffled commands at the newly controlled marker. A complete labelled copy reproduced the active learner. | Sham H was 4.29 [4.19, 4.38], below +5. Shuffled reversal accuracy was 58.09% [57.97, 58.21], outside the chance band. Inverted accuracy complements aligned accuracy by construction. The interaction adds no independent replication. |
| [13 · Coverage](../../experiments/13-command-coverage/NOTES.md) | Site balancing gained 16.29 [16.07, 16.53] over reference on the reference minority. S and C both passed sham recovery. C versus R combined an active gain of 18.70 with a shuffled loss of 13.39. | Targeting the less used command added 1.60 [1.51, 1.69] over S, missing +5. Sham H for C minus S was 0.01 [−0.07, 0.09]. C earned 860.33 fewer energy units than R in reversal at equal probe cost. No death process existed here. |
| [14 · Viability](../../experiments/14-exploration-and-viability/NOTES.md) | L beat the exchanged schedule Y by 8.069 [7.469, 8.675] lifetime points. Changing reserve alone changed 42.35% of diagnostic choices. | The full gate failed. L lost 2.954 points to greedy and 5.160 to random slots. Diagnostic timing gain was −0.130 [−0.190, −0.073]. Direct reserve and price comparisons are exploratory. L trailed the price-blind policy despite changing choices when price changed. |

H denotes balanced active accuracy minus shuffled accuracy. S and C in Stage 13 had identical scheduled sites. Stage 14 S pays the additional price only when a scheduled choice actually changes marker. Its action set differs from L. Stages 10–13 compare evidence and control over fixed horizons. Stage 14 adds an absorbing death state, a hidden boundary and training across lives. Comparing raw switch rates across that change would confound different risks and denominators.

## Findings that affect the next decision

### 1. The early intervention has a timing limit

The [approved diagnostic](../../experiments/14-exploration-and-viability/DESIGN.md) fixes 32 protected greedy probes and asks for the first choice before pulse 33. Only **4,049 of 32,768** reversal roots had a switch within those 32 observations. The other **28,719 (87.64%)** could not yet have seen changed feedback. A switch at bout 33 also supplies no evidence before that choice. All 114,876 corresponding reserve-by-price comparisons in those roots had identical first decisions across true and sham.

This is an archive coverage check, not a new subgroup efficacy result. The registered timing estimate includes every state. A subsequent switch can affect the 256-bout future. The result evaluates an early decision under uncertainty. It cannot identify the benefit of reacting to sustained deterioration after a switch. The diagnostic also assigns reserve afresh after protected probes. It contains no naturally evolving finite reserve during that prefix.

### 2. Useful information and a worthwhile purchase are separate claims

At states selected for exploration, redirecting and remembering beat redirecting and omitting by 0.850 points on average. Redirecting and remembering lost 0.837 points to following. These conditional means are descriptive. Over all states the registered choice-weighted memory contrast was +0.552 [0.444, 0.660], exploratory after the failed gate. Omission removes both the evidence update and the prediction-error update. It does not isolate either channel.

A positive L minus Y is also insufficient. Y inherited times from a different history, including a different hidden boundary in general. Recipient death left 2,504,780 planned redirects unused. This comparison measures the consequences of schedule exchange. It cannot hold realized exposure constant. The contrast with greedy matters especially in sham. Exploratory L minus G was +3.416 in reversal and −9.323 in sham.

### 3. Current condition, recent error and reserve trajectory differ

The [timing controller](../../src/probing/discovery/revisit/pulse/viability.rs) has four reserve bins, a price bit, a thresholded 16-probe error statistic, binned alternative exposure and a token bin. The action table has 144 state rows. At equal projected inputs it cannot directly distinguish two paths ending at the same reserve. Recent error and token use can indirectly correlate with a path. Their presence prevents claiming complete history blindness.

Reserve sensitivity establishes that an input can change decisions. It does not establish good regulation. The energy-blind comparison also changes state pooling. The training objective discounts future survival at 0.995 while evaluation measures undiscounted lifetime. Cumulative evidence may retain stale pre-switch history. Early token consumption, environmental severity and the objective mismatch remain competing explanations. None has been isolated as the cause.

### 4. Audit scope and allocation require explicit limits

- The approved assignment seeds reuse the same shuffle order in test panel i and practice panel i+1. The archived test direction/polarity code equals the following practice reserve/price code in all 256 positions for **127 of 127** adjacent pairs. Roots and worlds remain separate. This is a label-order dependency, with no demonstrated leakage of outcomes. Preserve the original panel bootstrap conditional on that allocation. Use disjoint stream identifiers across panels and roles in a future approved design.
- Full Stage 14 traces cover the 16 lowest selected roots, all in controller panel zero. The 2,584,533 checked events cover many steps but one trained panel. Other panels have complete summary and table checks. Most roots lack per-bout reserve records. The archive cannot reconstruct whole-cohort reserve trajectories from terminal balances, areas and redirect times alone.
- The labelled copy uses the same Rust update rule as the learner. Agreement verifies the record path. The independent Python reconstruction checks sampled behavior. Neither proves personal authorship. Full decision-by-decision training updates were not independently reconstructed from raw training events.
- The survival denominator is intact. For L, 112,261 lives survived, 58,799 ended at debit and 91,084 ended at settlement. All 262,144 count. The 72.62% matched accuracy among survivors and 31.10% alive-and-correct rate answer different questions. The latter does not assign cognitive errors to dead agents.

## Verification record

| Check | Result |
| --- | --- |
| Approval before instrument | Stage 10 `17dc0ca` → `d72ce16`, Stage 11 `f78faf0` → `8ef3091`, Stage 12 `2e33f58` → `f9da409`, Stage 13 `e1eef04` → `09a0882`, Stage 14 `b2b892e` → `0f5090b` |
| Release tests with desktop and ignored tests enabled | 31 library and 14 desktop tests passed. Formatting and Clippy passed with warnings denied. Includes full desktop recomputations for 11–13. Stage 14 desktop reads the archive. |
| Reanalysis from archived records | All five Markdown reports regenerated byte-for-byte. Stage 11 trigger counts and Stage 14 dashboard and survival exports also matched. No Stage 14 retraining or fresh research collection. |
| Trace checks | Stage 10 included 557,056 online records. Stage 11 verifier passed 1,605,632 events. Stage 12 and 13 sampled reconstruction ran inside each analysis. Stage 14 verifier passed 1,808 histories from 16 roots. |
| Storage | All 34 compressed archives passed gzip integrity. All 28 entries in the Stage 13 and 14 checksum manifests matched. Stages 10–12 lack equivalent standalone manifests. Git tracks those files. |
| [Additional read-only audit](check_archive.py) | Greedy was price-invariant across 131,072 pairs. L lifetime capped at the boundary matched across 131,072 paired branches. All eight L survival curves reconciled with summed lifetime including fatal attempts. Independent point calculations reproduced L−G, L−Y, timing gain and retained evidence. |

The checks test reproducibility and selected invariants. They do not constitute an external replication. Stage 14 has 128 training panels per variant. Repeated lives within a panel are dependent. Stages 10–13 resampled whole roots within direction and polarity. Preserve these units when quoting uncertainty. The [Stage 13 audit](../../experiments/13-command-coverage/NOTES.md) also documents two historical fixture root numbers reused at different polarities outside prior research cohorts.

### Recheck locally

Run the following from the repository root with assertions enabled. The review used Rust 1.96.0, Python 3.13.1, NumPy 1.26.4 and pandas 2.2.1. Use a fresh temporary directory to prevent the Stage 11 writer from modifying the archive.

```sh
set -eu
cargo fmt --check
cargo clippy --release --locked --offline --all-targets --features desktop -- -D warnings
cargo test --release --locked --offline --features desktop -- --include-ignored
out=$(mktemp -d)
for n in 10 11 12 13 14; do
    d=$(echo experiments/"$n"-*)
    base=$d
    if [ "$n" = 11 ]; then
        mkdir "$out/11"
        cp "$d"/*.gz "$out/11/"
        base="$out/11"
        python3 "$d/verify_trace.py" "$base"
    fi
    if [ "$n" = 14 ]; then
        base="$d/data"
        python3 "$d/audit_trace.py"
    fi
    python3 "$d/analyze.py" "$base" "$out" > "$out/$n.md"
    cmp "$d/README.md" "$out/$n.md"
done
cmp experiments/11-*/trigger-times.csv "$out/11/trigger-times.csv"
cmp experiments/14-*/dashboard.csv "$out/dashboard.csv"
cmp experiments/14-*/survival.csv "$out/survival.csv"
gzip -t experiments/1[0-3]-*/*.gz experiments/14-*/data/*.gz
for d in experiments/13-* experiments/14-*; do
    (cd "$d" && shasum -a 256 -c SHA256SUMS)
done
python3 reviews/stages-10-14/check_archive.py
```

## Git and documentation at inspection

At the reviewed revision, local main was eight commits ahead and zero behind the live origin main at `c39ec1a`. The pending changes comprised four commits for Stage 13 and four for Stage 14. The review itself is additional. Git integrity checks found no corruption. Unreachable trees and blobs were left alone. The untracked `pares.csv` matched the tracked [pilot export](../../pilot-pairs-with-lifetimes.csv) byte-for-byte. It was left untouched. The largest pending file is the 66,579,280-byte Stage 13 slot ledger. No history rewrite, cleanup, merge or publication was performed.

## Decision boundary

The series documents changes in behavior across controlled conditions. It does not demonstrate evolutionary adaptation across generations, biological autonomy, subjective meaning, broad enaction or transfer outside this arena. In the sense discussed in *The Embodied Mind* (revised edition, pp. 156, 173 and 205–206), the model operationalizes a narrow condition for continued coupling. Its survival objective, action alternatives and sensory projection are supplied.

**Proceed only to design review.** A future proposal must distinguish stability, recovery and deterioration at comparable current reserve, define what observable relationship with the environment is being measured, and separate information retained from survival cost. It must address clipping at the reserve cap, death and missing history, distinguish action expenditure from environmental change, and specify how to rule out a benefit from extra state capacity alone. Preserve sham, a simple baseline, fixed exploration and equal-root accounting. Define the success and failure rules before any implementation. No window, thresholds, cohorts, algorithm or run are authorized by this inspection.
