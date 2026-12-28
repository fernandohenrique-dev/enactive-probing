# Stage 17 · A small recognition gain left the role of preparation open

[Approved protocol](DESIGN.md) · [Results and six decision rows](README.md) · [Full intervals](intervals.csv) · [Audit](AUDIT.md) · [Checksums](SHA256SUMS)

**The primary criterion was missed.** Reading recent physical visits (H) instead of cumulative exposure (A) raised the net recognition score at 48 bouts from 1.692 to 2.311 points. The paired difference was **+0.619 points [95% interval +0.351, +0.896]**. Even its upper endpoint was below the approved +1 threshold. All other comparisons are exploratory.

The contrast comprises 809 additional positive pairs and two fewer negative pairs, a net difference of 811 over 131,072 assigned prefixes. In each positive pair, an agent that initially preferred the old site visited and subsequently preferred the new site after reversal while retaining the old preference in sham. The decision was read before the next pulse, after up to 48 opportunities to observe the changed relationship. The measure does not imply that learners anticipated a reversal.

H and A each retained all 32,768 held-out roots, four reserve–price settings, two continuations and 262,144 lives. H had 142,545 collapses and A had 146,156. Both branches must be alive to score recognition. The common-living sensitivity was +0.812 points [+0.405, +1.238]. Changing the denominator would change the question.

## What changed before the boundary?

H was ready in **23.415%** of assigned prefixes and A in **16.433%**. Readiness requires being alive with a token and having both sites and both action types in the preceding 12 completed probes. The difference of +6.982 points [+3.949, +10.053] straddles the +5 threshold. H's readiness fell from 36.031% for boundaries in bouts 1–64 to 6.962% for boundaries in 193–256. The late H advantage was still positive. These are different groups of assigned boundaries.

H had 14,473 dead prefixes, 28,758 without tokens, 6,128 with short histories and 51,022 without the required mix in otherwise eligible windows. Of the 30,691 ready prefixes, 778 lacked strict old preference. All stayed in the denominator.

At the boundary, 1,010 H prefixes could redirect just as the last alternative was about to disappear. H redirected on 853 and restored readiness on 846 in each branch. One redirect ended in collapse in each branch. This is a small, selected subset. The controlled test of the learned rule tells a different part of the story. Reading the same frozen snapshots with the alternative absent versus present produced a supported net change of **−0.201 points [−4.309, +3.634]**. The interval missed the +5 requirement despite adequate support. Both flip directions occurred. The zero table always followed.

## What did the history contribute?

Two findings limit a simple account in terms of preserving evidence.

1. **The effect depended on the continuation policy.** With A after the boundary, earlier H behavior gained +3.541 points over earlier A behavior. With H after the boundary, earlier H behavior lost 2.987 points relative to earlier A behavior. Both mixed histories scored above either uninterrupted policy. The evaluator changes policies precisely at the hidden boundary. The agents cannot do that on their own. The crossover carries reserve, tokens, exposure and evidence together. It cannot identify which component explains the contrast.
2. **Removing one recent observation gave no clear loss.** Intact H minus H with that record omitted was −0.029 points [−0.064, +0.008] overall. There were 29,913 eligible removals, 689 without an older record, 7,193 identical cell pairs and 22,031 genuinely different pairs. Older minus recent omission was −0.002 points [−0.032, +0.027]. The observation table pools counts without timestamps. These tests leave open whether several observations matter together.

The redirect-recency control D reached 2.322 recognition points. H minus D was −0.011 [−0.203, +0.174]. There is no established advantage specific to tracking *which physical site* was visited. A formal equivalence claim for H and D was outside the protocol.

## What did the gain cost?

H lived **1,967.79** bouts on average and A **1,911.75**, a difference of 56.04 bouts or +1.368 lifetime points [+0.091, +2.647]. Both branch lifetime intervals and the pooled end-survival interval cleared the −2 margin. The probability of remaining alive with a token at +48 did not clear that safeguard in either branch. The full viability criterion is therefore unresolved.

Against greedy choice H gained 4.880 lifetime points in reversal and lost 5.286 in sham, averaging −0.203 points overall. Against random slots it gained 3.454 in reversal and lost 8.179 in sham, averaging −2.362 [−3.362, −1.427]. Rigid refresh (K) had the highest readiness and lifetime, 92.145% and 54.263% respectively. H gained 0.351 recognition points over K while losing 6.222 lifetime points. These comparisons show why a single recognition score is insufficient.

Exchanging H sham schedules preserved planned sham slots as a set. H realized 9.890 more redirects than Y in reversal and 6.528 more in sham on average. An H advantage over Y therefore mixes the fit of a schedule to its recipient with exposure and survival differences.

For the fee audit, 110,883 reversal donors had a complete schedule. Another 5,716 died in the 12-bout window. Across complete donors, paid reversal replay matched the factual records, 967 ordinary reversal copies died and no waived reversal copies died. In sham, 353 paid, 116 ordinary and 224 waived copies died. The [energy table](README.md#twelve-bout-energy-audit) uses only sets with all six copies complete. The same action schedule can have different consequences under different mappings. The contrasts do not assign causes to individual losses.

## Interpretation

The first decision missed. The second remains inconclusive. The third missed its supported sensor criterion. The fourth remains inconclusive because the single-record intervention did not establish a benefit. The fifth lacks evidence of an H advantage over D and fails to establish the required survival safeguard against R. The directional and retained-switch checks in the sixth row cleared their numerical margins. None of the later checks rescues the primary claim.

The most informative unresolved question is why both policy exchanges improved the short-term score. Possible explanations include the distribution of remaining tokens, the observations accumulated before the boundary and the timing of later redirects. This study cannot separate them. No further study is authorized here.

## Archive guide

Each compressed file under [data](data/) contains eight consecutive panels. The numeric suffix is the first panel. The held-out panel number is the integer part of (root − 540000) / 256. Contexts 0–3 are reversal and 4–7 are sham, ordered in each branch by reserve 64 then 192, and within reserve by price 0 then 4. Setting is context modulo four.

| File family | Contents |
| --- | --- |
| training, tables | Practice assignments, outcomes, Q values, update counts and deployment occupancy. Epoch 64 is read only on standardized snapshots. H1 shares the final H table. |
| lives, stats | One row per life. Death 0 means survival, 1 debit and 2 settlement. First is the first completed new-site observation from b, with zero for none. Expiry counters include b. Base and fee are actual charges. |
| slots | Positive hexadecimal gaps between realized redirect times, starting at zero. For Y, look up the paired donor's H sham row at the same setting for the full plan. An empty sequence means no redirect. |
| windows | Frozen ordinary choices out of 32, with −1 for death, at offsets 0, 12, 48 and 256. The common pre-boundary row is stored once. Marker, action and command masks use the newest event as the low bit. For live rows reason 0 means warm-up, 1 no decline, 2 unmixed actions, 3 equal returns, 4 lower redirect returns, 5 higher. |
| scores | Acquisition and surviving matched checkpoints. New is free choice out of 32. Stay plus leave is the number correct out of 64 matched decisions. Absent late rows count zero for alive-and-correct. |
| bits | Both readouts at each epoch for living H prefixes. Row 1 is row 0 plus nine. Gaps are redirect minus follow. The support filter also needs a token and full window. |
| forks, copies | Eligibility, record times and count-cell indices, crossover and omission outcomes. Time 1 is the first challenge decision, time 0 the last acquisition record. Cell −1 indicates absence. Cell index is 8 × marker + 4 × command + 2 × pulse + food. |
| charge | Six controlled futures for each complete H reversal schedule. The lowest mask bit is the first action. Branch 0 is reversal. |
| trace | Full shared acquisition, main challenge and diagnostic continuations on the lowest held-out root in each direction of each panel. Context 8 denotes acquisition. Pulse 2 means death before feedback. |

[Panel estimates](panels.csv) store numerators and denominators, including the scale factor in each numerator. [Intervals](intervals.csv) use the same 10,000 whole-panel draws for all 2,787 measures. Undefined conditional estimates are recorded as nan. In branch-specific names, 0 denotes reversal and 1 denotes sham. The paired recognition primary is “recognition48 H-A”. A suffix of 4096 on a recognition measure indicates challenge end.

## Reproduction

Use the locked Rust toolchain dependencies, Python 3, NumPy and pandas. Keep assertions enabled. The default checks read only the archive. Use a new directory for regenerated reports.

```sh
D=experiments/17-preserving-alternative-experience
(cd "$D" && shasum -a 256 -c SHA256SUMS)
python3 "$D/check_primary.py"
python3 "$D/audit_trace.py"
python3 "$D/analyze.py" "$D/data" target/check17
python3 "$D/report.py" target/check17 > target/check17/README.md
for file in dashboard.csv panels.csv survival.csv intervals.csv README.md
do
    cmp "$D/$file" "target/check17/$file" || exit 1
done
```

For fresh simulation allow about 4 GiB beyond the checkout and build files. Both raw and packed output directories must be new.

```sh
cargo test --release --locked --offline --features desktop
cargo run --release --locked --offline --bin embodied-mind-rust -- --stage 17 --output target/repeat17
python3 "$D/pack.py" target/repeat17 target/repacked17
python3 "$D/analyze.py" target/repacked17 target/reanalysis17
python3 "$D/check_primary.py" target/repacked17 target/reanalysis17
python3 "$D/audit_trace.py" target/repacked17
python3 "$D/report.py" target/reanalysis17 > target/reanalysis17/README.md
diff -u "$D/README.md" target/reanalysis17/README.md
```
