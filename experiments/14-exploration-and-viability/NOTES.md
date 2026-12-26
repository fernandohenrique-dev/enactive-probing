# Stage 14 · A useful observation can still be a poor purchase

[Approved protocol](DESIGN.md) · [Estimates and interval checks](README.md) · [Survival counts by bout](survival.csv) · [Archive](data)

**The primary contrast passed. The full claim of useful learned timing failed.** The learner L lived 330.5 bouts longer on average than Y, which received a schedule from another history. Yet L lived 121.0 fewer bouts than the ordinary greedy policy G. In a separate test where we could compare the consequences of both actions at the same decision, L selected slightly worse moments than a random allocation at the same expected rate.

## What was measured

Each of 128 training panels contained a full timing learner L, a reserve-blind learner E and a price-blind learner P. Each variant practiced on the same 256 lives per panel. Timing values carried across practice lives. Each life started with a fresh evidence table and 512 protected acquisition bouts. On the held-out panel the timing values froze and the evidence table kept learning. Death stopped all interaction. Lifetime includes the fatal attempt. Survival at the horizon requires positive reserve after settlement.

The 32,768 test roots each contributed eight contexts. The primary unit for inference was the whole trained panel. Every arm includes 262,144 lives, with equal weights for each context. L lost 58,799 lives before a pulse and 91,084 at settlement. The remaining 112,261 finished alive. **All 149,883 collapses count.** L’s final matched accuracy was 72.62% among survivors. The fraction alive and correct over all assigned lives was 31.10%. These answer different questions.

## Where the apparent advantage came from

| Policy | Mean bouts | Lifetime in reversal | Lifetime in sham | End survival in reversal | End survival in sham |
| --- | ---: | ---: | ---: | ---: | ---: |
| L · Learned | 1,849.56 | 10.15% | 80.16% | 5.86% | 79.78% |
| Y · Exchanged schedule | 1,519.05 | 7.91% | 66.26% | 3.82% | 65.72% |
| G · Greedy | 1,970.55 | 6.73% | 89.49% | 1.35% | 89.32% |
| E · No direct reserve | 1,521.54 | 7.93% | 66.36% | 3.96% | 66.06% |
| P · No direct price | 1,897.33 | 10.24% | 82.40% | 5.88% | 82.03% |
| R · Random slots | 2,060.92 | 8.01% | 92.62% | 2.66% | 92.53% |
| S · Balanced sites | 2,016.18 | 7.21% | 91.23% | 1.84% | 91.11% |

Lifetime is the mean percentage of the 4,096-bout horizon started alive. Each branch averages both reserves and both prices. End survival measures how many completed that horizon alive.

- **Schedule exchange.** L minus Y was +8.069 lifetime points [7.469, 8.675], above the +2 margin in the pooled comparison. A→B and B→A differed by +0.084 [−0.279, 0.442]. All eight context estimates were positive. The contrast was much larger in sham (+13.901) than in reversal (+2.237). Y inherited times alone. Its donors could die, and recipients died before executing 2,504,780 planned slots. The transferred schedules matched planned timing within each stratum while realized exposure differed. This contrast alone cannot identify useful timing.
- **Ordinary baseline.** L minus G was −2.954 [−3.722, −2.184]. The frozen 64-episode policy reached 42.906% lifetime and the final policy reached 45.155%. Both trailed the zero-episode greedy baseline at 48.109%. In exploratory branch comparisons L gained 3.416 points over G in reversal and lost 9.323 points in sham. At low reserve and a surcharge of four, sham lifetime fell from 89.18% with G to 65.64% with L.
- **Scheduled alternatives.** L fell below both noninferiority margins against R and S. L minus R was −5.160 [−5.947, −4.370] and L minus S was −4.068 [−4.843, −3.296]. True-minus-sham retained switching was 3.101 points higher under L than R [2.621, 3.594]. Absolute retention in true reversal was only 4.64% for L. The environmental change imposed a severe survival constraint across policies.

## Testing one decision in three futures

The diagnostic starts with the same protected 32-bout extension of the greedy history. On bout 33, F follows, X redirects, and M takes X’s action and immediate outcome while omitting the observation from both memory channels. All three resume the same frozen policy. The resulting 256-bout lifetime measures refer to these standardized states. They cannot establish the value of every redirect later in a life.

L chose to redirect in 65.03% of diagnostic states. Among those states, X lost 0.837 lifetime points against F but gained 0.850 against M. The observation helped relative to forgetting it, while following would have produced a longer life on average. The prespecified within-controller and within-context timing gain was **−0.130 points [−0.190, −0.073]**. The weighted contribution of retaining the observation was +0.552 [0.444, 0.660]. The latter is exploratory because the earlier gate failed.

## Reserve and price

Changing only the initial diagnostic reserve changed 42.35% of choices. L outlived E by 8.008 points [6.884, 9.149]. Changing only the quote changed 43.46% of choices. L trailed P by 1.166 points [−2.238, −0.077]. These exploratory comparisons distinguish responsiveness to a signal from a survival benefit. E and P can infer some conditions indirectly. Removing a coordinate also changes how experience is shared among table cells.

Exploration was optional. Across all contexts L used 46.66 redirects per life on average. It spent all 64 in 146,703 lives and used none in 12,396. In 17,346 lives it redirected on every opportunity from the outset through exhaustion or earlier death. The study does not establish a universally useful timing strategy, biological autonomy or learning the timing policy within a single life. M4 remains historical.

## Verification and limitations

Written authorization and stream conventions were recorded in `b2b892e` before engine commit `0f5090b`. Off-sample fixtures checked Stage 13 acquisition and assay agreement, independent draw keys, input masking, terminal boundaries, clipping, budgets, frozen forks and memory omission. During execution the correctly labelled copy had to agree on every evidence update and assessed decision. The archive checks cover assignments, reciprocal donor prefixes, training update counts, frozen occupancy, ledger conservation, complete denominators and survival at every checkpoint. The [trace audit](audit_trace.py) reconstructed 2,584,533 records across 1,808 histories from the lowest eight roots in each direction. It verified world alignment, inputs, selected actions, pulses, evidence-based decisions, energy transitions and fork outcomes. The audit keeps the two interleaved members of each reciprocal pair separate.

The controller repetitions follow the approved deterministic assignment. The adjacent assignment seed ranges overlap across different panel indices. Test assignment seed 142015 + i also permutes training cells for panel i + 1 where present. This shares permutation order across different label sets. Training and test worlds, root IDs, timing tables and action histories are disjoint. Intervals follow the approved panel bootstrap conditional on that allocation. No tuning, root substitution or follow-up collection was performed. The extra L versus G, R and S branch intervals are exploratory.

## Archive guide

The [compressed CSVs](data) use three-digit suffixes for the first of 32 consecutive controller indices in a shard. The [checksums](SHA256SUMS) also cover the desktop and survival exports.

| File | Interpretation |
| --- | --- |
| training | Assignments, terminal status and timing updates per training life and variant. Controller index is floor((root − 200000) / 256). |
| tables | Q values, action update counts and held-out occupancy by controller, variant, epoch and state. The mixed-radix order is reserve, price, error, alternative visits and tokens with sizes 4, 2, 2, 3 and 3. A masked coordinate uses bin zero. |
| lives | All 2,621,440 challenge outcomes, including three intermediate variants. Controller index is floor((root − 240000) / 256). Death 0 means alive, 1 means debit and 2 means payoff. Final new choices use −1 after death. First revisit 0 indicates none. Quoted liability is twice bouts plus the price times marker-only and both changes combined. Debit is the amount actually paid. |
| slots | Executed slots, including scheduled coincidences for S. Each period-terminated hexadecimal value is a positive gap from the previous bout, starting at zero. For Y the donor key in lives points to the full planned L schedule. |
| scores | Shared acquisition A at context 8, followed by living checkpoints. Matched counts are out of 32 per command or outcome class. Missing checkpoints follow collapse. |
| forks | Original decision d and three restricted lifetimes in bouts, plus energy after the first forced action. X and M share the first balance. |
| trace | Sampled online histories, acquisition A, protected extension B and diagnostic futures F, X, M. Pulse 2 means the debit ended the life before a pulse. Protected rows use zero energy placeholders. World fields use physical left and right sides. |

Context codes 0–3 are true and 4–7 are sham. Add 2 for high reserve and 1 for high price within each branch. The [desktop export](dashboard.csv) contains arm index, context (8 for pooled), lifetime percentage, mean redirects, retained switching percentage and survival percentages from bout 0 to 4,096 in steps of 64. Arm order is L, Y, G, E, P, R, S, L64, E64, P64. The [survival export](survival.csv) gives the full counts after each bout.

## Reproduction

Use Rust 2024 and Python 3 with NumPy and pandas. The analysis used NumPy 1.26.4 and pandas 2.2.1. Run from the repository root. These commands verify the archive without repeating training.

```sh
D=experiments/14-exploration-and-viability
mkdir -p target/check14
(cd "$D" && shasum -a 256 -c SHA256SUMS)
python3 "$D/audit_trace.py"
python3 "$D/analyze.py" "$D/data" target/check14 > target/check14/README.md
for f in README.md survival.csv dashboard.csv; do diff -u "$D/$f" "target/check14/$f"; done
```

To repeat training and all evaluations choose new raw and compressed output directories. Each worker owns complete panels. The engine and packer refuse existing output directories.

```sh
cargo test --release --locked --features desktop
cargo run --release --locked -- --stage 14 --output target/new14
python3 "$D/pack.py" target/new14 target/new14-data
python3 "$D/audit_trace.py" target/new14-data
python3 "$D/analyze.py" target/new14-data target/new14 > target/new14/README.md
diff -u "$D/README.md" target/new14/README.md
```
