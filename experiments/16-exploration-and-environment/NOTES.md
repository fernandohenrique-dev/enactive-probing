# Stage 16 · The agent often lacked a comparison when the environment changed

[Approved protocol](DESIGN.md) · [Full results](README.md) · [Paired intervals](intervals.csv) · [Descriptive breakdown](breakdown.csv) · [Audit record](AUDIT.md) · [Checksums](SHA256SUMS)

**The primary viability criterion was missed.** Correctly paired A averaged 1,932.05 bouts alive. The shuffled control P averaged 1,958.84. The paired difference was **−0.654 percentage points** of 4,096 bouts, with a 95% interval of **−1.623 to +0.321**. In bouts, the difference was −26.79 [−66.46, +13.17]. The interval crosses zero and excludes the approved +2-point target. It leaves the direction of a smaller difference unresolved.

A and P each retained all 262,144 assigned lives. A had 56,740 deaths at debit and 88,167 at settlement. P had 55,772 and 87,425 respectively. The interval resamples all 128 paired panels with their full histories. Every subsequent comparison is exploratory under the approved sequence.

## What the agent could see

One 144-row table learned 288 state–action values. In a decline of at least 12 units over 12 completed bouts, A compared mean settlement on redirects after their surcharge with mean settlement on ordinary probes. It received a neutral code if there was no usable comparison. The history uses more information per entry than the preceding study, within the same number of slots and bytes. The agent never saw a causal label, a replay or an announcement that the world had changed.

P shuffled the association between settlements and action type inside each lookup. Its physical observations remained intact. As its choices changed, its subsequent experiences could diverge from A. At deployment, feeding shuffled histories to the same frozen A table (Api) reduced average lifetime by 0.420 points [0.230, 0.611] relative to A. Giving it only the neutral code (A0) yielded an A minus A0 difference of −0.317 [−0.704, +0.064]. The shuffle also disturbs temporal consistency across overlapping windows. The deployment comparison cannot establish that A identified causes or improved survival over a learner trained with shuffled input.

## Three interventions, three different questions

The evaluator started copies from each pre-boundary A history. It changed the mapping, waived the surcharge or suppressed the redirects. Copies shared world draws, recomputed proposals and learned separately. The main comparison used the binary schedule from the actual reversal window. Donor selection makes these results specific to the schedules encountered. Each signed value below is a mean difference in **reserve units over 12 bouts** on complete copies. Positive means reserve lost in the indicated contrast.

| Contrast | Price 0, 56,879 complete | Price 4, 52,646 complete |
| --- | ---: | ---: |
| Environmental change under ordinary probes, S0 − R0 | +37.956 | +38.932 |
| Environmental change on the paid schedule, S1 − R1 | +31.369 | +35.582 |
| Direct fee on reversal, RW − R1 | 0 | +2.839 |
| Direct fee on sham, SW − S1 | 0 | +2.838 |
| Taking the alternative with fees waived on reversal, R0 − RW | −0.962 | −0.550 |
| Taking the alternative with fees waived on sham, S0 − SW | +5.625 | +2.801 |

For example, in the paid setting after reversal, taking the scheduled actions with fees waived left an average of 0.550 more units than ordinary probing. Charging the fee cost 2.839 units. In sham the same binary schedule with fees waived left 2.801 fewer units than ordinary probing. This action contrast includes displaced opportunities, new evidence and changes to subsequent proposals. The effect depends on the mapping. These differences cannot be read as independent properties of the agent or as a decomposition of every death.

The evaluator verifies both paths from ordinary sham to scheduled reversal on complete histories. One changes the mapping first, then the action, then the fee. The other changes action and fee under sham before changing the mapping. Their totals must agree. Truncated copies have no complete-window attribution. Their deaths count in the survival records.

## What prevented a two-source claim?

Of 131,072 assigned prefixes, 15,552 ended before the boundary, 4,929 lost the reversal donor during the window and 1,066 had a truncated comparison. That left 109,525 complete factorial comparisons. All 16 patterns are reported. The two designated patterns were highly asymmetric.

- **Schedule-dependent decline (1010)** appeared in 1,298 prefixes across 123 panels, or 0.9903% of all assignments. The required 1% meant at least 1,311. The shortfall was 13. Using the sham schedule instead gave 1,569 cases. The sensitivity donor cannot replace the primary donor.
- **Mapping-dependent decline (1100)** appeared in 63,576 prefixes across all 128 panels. A returned neutral in 59,020 of them (92.83%). In 58,247 it had only ordinary probes, in 429 only redirects, and in 344 the means tied. The remaining 4,556 included 1,184 correct and 3,372 incorrect classifications.

A descriptive cross-tabulation after the primary analysis separates the 1,298 schedule-dependent windows. Waiving the fee removed the decline in both mappings in 202, in just one mapping in 220, and in neither in 876. Those 876 include 685 already free windows and 191 paid windows. In this last group the decline persisted with the alternative action even at zero incremental fee and disappeared under ordinary probing. The schedule label alone cannot be interpreted as a fee label. The [breakdown](breakdown.csv) also records the 250 mapping-dependent windows in which the fee waiver removed reversal decline. No additional inferential test was introduced.

With half credit for abstentions, balanced accuracy reached 60.33% [59.14, 61.55]. The schedule class scored 72.38%, the mapping class 48.28%. The advantage over exact shuffling was 5.62 points [4.63, 6.60]. The mapping class fell below the required 50% and the advantage interval crossed the +5 margin. Insufficient support was therefore only one of several limitations. In the free stratum both classes reached the support minimum, but balanced accuracy and the advantage over shuffling both crossed their respective margins.

## Did pairing help allocate exploration?

All 524,288 scheduled positions remained in the decision denominator. There were 94,945 already dead, 115,578 alive without tokens, zero incomplete and 313,765 eligible. Only 27,973 combined decline, a token and both recent actions. At equal reserve, 5,555 positions had variation in the difference between actual and expected shuffled actions within a matching group. Exact token matching reduced that count to 477.

| Contribution over all positions | Percentage points of 256 bouts | Paired 95% interval |
| --- | ---: | ---: |
| Correct pairing versus exact shuffling | +0.00393 | −0.00105 to +0.00889 |
| Pairing after controlling for redirect frequency | −0.00075 | −0.00247 to +0.00091 |
| Selected redirect versus following | −0.04273 | −0.06034 to −0.02572 |
| Retaining first evidence after the same redirect | +0.01423 | +0.00356 to +0.02483 |

Retaining information after a redirect helped on this exploratory comparison. Taking those redirects had negative estimated net value. At b+48, 54.59% of A lives and 56.87% of P lives were alive with a token. Their paired difference was −2.29 points [−6.09, +1.55]. There is no demonstrated preservation of later opportunities.

Whole-life A exceeded fresh T and N by 6.219 and 2.700 points. It trailed greedy by 0.941 and random slots by 3.215. Against greedy it gained 3.024 points after reversal and lost 4.906 in sham. Physical direction differences fell inside the equivalence band, while neither direction established an advantage over P. Comparisons with the preceding encoding cannot isolate the usefulness of pairing, since the neutral state also merges stability, recovery and missing observations.

**Research conclusion.** The simulator can distinguish these controlled consequences under specified conditions. The agent's own discrimination and its use for improved survival remain unestablished. Most often, the agent lacked a recent alternative to compare when the mapping mattered. The study does not establish independent causal representations, broad enaction or autonomy. The remaining uncertainty is whether a temporal comparison is available at the moment it is needed. No further stage is authorized.

## Provenance and verification

Written approval and the three-way correction were committed in `e3875f8` before engine commit `e5fee62`. The release run completed all 128 panels in 4 minutes 4 seconds using six workers. It used 32,768 distinct practice roots and 32,768 held-out roots. Each trained policy used 256 episodes per panel. Epoch 64 is descriptive only. Aπ and AØ use identical A values and counts. Their file labels are Api and A0. M4 remains historical.

All 1,280 temporary panel files were compared with 46 compressed archives using hashes of uncompressed content with one shared header per shard. Only the verified redundant temporary files were removed. The independent primary check reads the life records directly and resamples the panel differences without using the main analysis code.

**Audit incident.** The first independent Python replay stopped at the payout assertion. The checker had overwritten the scalar current payout with a list of prior settlements. The original failed condition was `assert pay == 24 * food - 12`. Separating the two variables fixed the checker. The Rust engine, data, allocation, thresholds and statistical comparisons were unchanged. Interpretation was held until a complete replay passed. The corrected checker verified 58,946,719 records in 38,404 histories on the lowest held-out root of each direction in every panel. This sample covers 256 roots. The engine checked the labelled copy throughout and reproduced the factual donor windows on complete schedules.

### Archive guide

The practice panel is (root − 400000) divided by 256 with integer truncation. Evaluation uses 440000. Numbered data shards start at the indicated panel and cover 32 panels each, or eight for traces. Contexts 0–3 are reversal and 4–7 sham. Within each branch the settings are 64/+0, 64/+4, 192/+0 and 192/+4. Old marker zero is A. Context 8 is acquisition. In the traces A at context 8 means acquisition and A at contexts 0–7 means the correctly paired policy.

- Training, tables, lives, scores, slots and traces follow the [Stage 15 conventions](../15-reserve-trajectory/NOTES.md#reading-the-files). Reasons count warm-up, non-decline, one-action, tied, low, high and forced-neutral timing inputs. S spends slots even when the marker stays unchanged.
- Forks cover both offsets. Reason 0 means eligible, 1 dead, 2 exhausted and 3 incomplete. Ledger records all living windows including exhausted ones. F, X and M are future attempts. M keeps the complete timing event while suppressing the first ordinary evidence update. Zero unavailable future lengths contribute zero. Ignore placeholder state and code digits for dead positions.
- Copies use donor 0 for reversal and 1 for sham. Reason 1 means dead before b, 2 incomplete donor schedule, 0 available. Mask bit zero is the first scheduled decision. R/S denote mapping and 1/0/W denote scheduled, ordinary and fee-waived. Missing copies use −1. In [effects](effects.csv.gz) pattern is a decimal integer whose four-bit binary form is R1 R0 S1 S0. A missing pattern is −1. Continuous contrasts are blank outside complete windows.
- [Decisions](decisions.csv.gz) records the four matching analyses, code probabilities p0–p2, q as expected shuffled redirect, independent lookups, counts, first outcomes and contributions. [Panel estimates](panels.csv) contain panel means and the numerators and denominators for conditional resampling. [Survival](survival.csv) records survivors after each bout. The dashboard subsamples every 64 bouts.

## Reproduction

Run from the repository root with the Rust 2024 toolchain, Python 3, NumPy and pandas. Keep assertions enabled. The archive was checked using Python 3.13, NumPy 1.26.4 and pandas 2.2.1.

```sh
D=experiments/16-exploration-and-environment
(cd "$D" && shasum -a 256 -c SHA256SUMS)
python3 "$D/audit_trace.py"
mkdir -p target/check16
python3 "$D/analyze.py" "$D/data" target/check16 > target/check16/README.md
python3 "$D/check_primary.py" "$D/data" target/check16
python3 "$D/breakdown.py" target/check16
for file in README.md dashboard.csv survival.csv decisions.csv.gz effects.csv.gz panels.csv intervals.csv breakdown.csv
do
    cmp "$D/$file" "target/check16/$file" || exit 1
done
```

For a fresh simulation allow at least 6 GiB of workspace and use new directories. The optional desktop archive opens without training. The following commands assume locally cached Rust dependencies.

```sh
cargo test --release --locked --offline --features desktop
cargo run --release --locked --offline --bin embodied-mind-rust -- --stage 16 --output target/repeat16
python3 "$D/pack.py" target/repeat16 target/repacked16
mkdir -p target/reanalysis16
python3 "$D/analyze.py" target/repacked16 target/reanalysis16 > target/reanalysis16/README.md
python3 "$D/audit_trace.py" target/repacked16
python3 "$D/check_primary.py" target/repacked16 target/reanalysis16
diff -u "$D/README.md" target/reanalysis16/README.md
```
