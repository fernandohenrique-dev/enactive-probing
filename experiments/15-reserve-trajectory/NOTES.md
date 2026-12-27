# Stage 15 · The same reserve can prompt different actions

[Approved design](DESIGN.md) · [Complete results](README.md) · [Full-precision intervals](intervals.csv) · [Checksums](SHA256SUMS)

**The policy changed its choices with recent reserve history. The experiment did not establish that using the correct history improved timing.** At the same current reserve, the estimated advantage over exchanging history labels was **−0.00335 percentage points** of a 256-bout future. The paired 95% interval was **−0.01001 to +0.00323**. That amounts to −0.0086 bouts per assigned decision, with an interval from −0.0256 to +0.0083. The interval includes zero and lies well below the design's 0.5-point benchmark for a small positive effect.

The first ordered check is inconclusive. **All subsequent findings are exploratory.** The overall claim did not pass. We kept the original thresholds, windows, panels and denominators throughout.

## What changed the decision?

The agent received one of three codes for its last 12 completed bouts. A change of at least +12 meant recovery, a change of −12 or worse meant deterioration, and everything between meant approximate stability. We supplied this definition. The policy learned the values of following its ordinary proposal and redirecting to the other site. It retained one 144-row table, two actions per row and the original rolling buffer.

At each eligible decision we changed only the code read by the frozen table. For each comparison we restricted the calculation to matching groups with actual examples of both histories. Each pair exceeded the 1% support threshold and occurred in all 128 panels.

| Codes compared | Supported decisions | Different action | Paired 95% interval |
| --- | ---: | ---: | ---: |
| Deterioration and stability | 30,630 | 26.35% | 23.10–29.94% |
| Deterioration and recovery | 21,839 | 54.24% | 49.82–58.60% |
| Stability and recovery | 28,693 | 39.21% | 32.99–45.83% |

Both directions of change occurred. For example, switching the input from deterioration to recovery made 26.36% of those decisions change from follow to redirect and 27.88% change the other way. A comparison of average redirect rates alone could conceal that sensitivity. Three codes can influence a binary choice differently across settings even though only two actions exist at any one decision.

## When was there a choice?

Each of 32,768 held-out roots supplied eight contexts and two checkpoints, 12 and 48 bouts after the hidden boundary. The 524,288 scheduled positions split into 142,034 already dead, 209,276 alive with no token, zero incomplete and 172,978 eligible. Unavailable positions contributed zero opportunity. No dead agent received a simulated future. Death on the scored attempt still counted that attempt.

Only 68,105 positions had a second observed code in their exact reserve group. Just 28,632 positions, **5.46% of the full denominator**, belonged to groups where exchanging observed codes could change the action. The descriptive timing estimate conditional on that last subset was −0.061 points. The primary analysis used every position.

The primary match holds panel, branch, starting reserve, price, offset, current reserve integer, exposure bin and token bin fixed. The recipient retains its own exact tokens and evidence. Requiring donors to have the same exact token count cut overlap to 8,083 and left 1,359 positions with different actions. All three pair shares fell below 1% in that sensitivity check. The timing interval still crossed zero, as it did after excluding capacity contact and when matching separately by direction. The direction difference met the equivalence margin. Neither direction established a positive timing effect.

## What did another probe buy?

The selected redirects cost **0.0538 points** on average against following at the same decisions (net effect −0.0763 to −0.0314). Retaining the first redirect observation contributed **+0.0090 points** (−0.0054 to +0.0234). Both estimates include unavailable positions. The first comparison includes the cost of giving up the ordinary probe. The second holds the first physical action and energy consequences fixed.

This distinction matters after reversal. Retaining evidence there was associated with +0.0402 points (+0.0208 to +0.0600), while taking the redirect instead of following yielded −0.0143 points (−0.0438 to +0.0158). In sham, the net estimate was −0.0932 points (−0.1300 to −0.0573). Evidence can be useful once collected even when the decision to collect it has no demonstrated net benefit.

## Did the policy preserve viability?

T averaged **1,725.99 of 4,096 bouts** and survived to the end in 39.82% of lives. All 157,770 collapses counted, including 62,204 at debit and 95,566 at settlement. The comparison with L uses a fresh implementation of the Stage 14 rule trained on the same new assignments. B is the closer control for the change of sensor because it matches T's window and exposure bins.

| Whole-life comparison | T minus comparator, pp | Paired 95% interval |
| --- | ---: | ---: |
| B · matched prediction error | +0.981 | −0.426 to +2.412 |
| L · original Stage 14 encoding | −2.595 | −3.784 to −1.397 |
| G · ordinary greedy | −6.206 | −7.185 to −5.238 |
| R · one random slot per window | −8.311 | −9.296 to −7.341 |
| S · balanced scheduled sites | −7.260 | −8.242 to −6.295 |
| N · surcharge added back | −1.598 | −2.729 to −0.459 |
| Y · another T agent's schedule | +7.599 | +6.866 to +8.314 |

T gained 1.30 points over greedy in reversal and lost 13.71 points in sham. It also fell short of the competitiveness margins against both scheduled controls. Its retained switching contrast against R was +1.044 points (+0.817 to +1.303). Changing site and staying alive are different outcomes. Y preserves planned schedules only and can lose opportunities through death. Beating Y cannot establish correct history use.

## What reserve history tells us about the environment

Among eligible windows, deterioration occurred in 67.66% after reversal and 35.42% in sham. Across all assigned positions those shares were 18.74% and 13.56%. The surviving populations differ. A decline can also result from the policy's own spending. Adding back the surcharge changed the category in 33,693 paid windows on the same T histories and in zero free windows. N learns separately and its trajectories can diverge. Of 44,626 stable windows, 29,121 had six-bout changes of opposite signs. Near-zero net change can conceal substantial movement.

The narrow finding is that the trained policy used a supplied temporal distinction. This study leaves open whether it could discover the distinction itself or learn to reserve probes for situations in which information would repay its cost. It establishes neither biological autonomy nor an internal representation of a reversal. No subsequent experiment is authorized by this result.

## Provenance and verification

- Written approval was recorded in `3310368` before engine commit `d31ebc5`. The run used the release CLI, six workers and all 128 panels. Each of T, B, L and N trained on 256 episodes per panel. G represents the zero table. Frozen epoch 64 results are descriptive. Epoch 256 was the fixed endpoint. M4 remains historical.
- The shared Rust transition checks the labelled copy, energy identities, fork decisions and the complete first physical outcome of X and M. Fixtures cover acquisition separation, code thresholds, fixed capacity, off-sample bridges, clipping, fatal attempts, state isolation and exhaustive small exchanges.
- Independent analysis checked every assignment, occupancy total, yoke prefix, death, checkpoint, T token count and chosen continuation length. It reconstructed 2,075,736 ledger entries in 172,978 complete windows. Independent trace playback checked 44,769,960 entries in 29,335 histories on the lowest root per direction in each panel. The remaining roots have summary records and diagnostic ledgers, without full bout traces.
- All 1,024 temporary panel files were compared against their 38 compressed archives before removing the redundant temporary copies. Archives contain one shared header per shard. The results use 10,000 paired whole-panel draws with PCG64 seed 152016. Counts for supported-pair ratios are summed before division in each draw.

## Reading the files

Each data shard suffix gives the first panel. Trace shards cover eight panels each. Other numbered shards cover 32. Training and tables cover all 128. For held-out roots the panel is the integer quotient of (root − 340000) by 256. Practice starts at 300000. Contexts 0–3 are reversal and 4–7 sham. Within each branch the settings are 64/+0, 64/+4, 192/+0 and 192/+4. Old marker 0 is A. Acquisition uses context 8.

- `lives` records death 0 for survival, 1 for debit and 2 for settlement. `slots` uses successive positive hexadecimal time gaps separated by dots. `scores` records the acquisition assay once per root and later assays for survivors. Living counts are checked against the life records.
- `forks` lists every position. Reason 0 is eligible, 1 dead, 2 exhausted and 3 incomplete. Unavailable futures are zero. Dead states use −1 for unavailable coordinates. F, X and M give attempts including the scored decision. `post_*` is energy immediately after it. `ledger` contains the previous 12 bouts for each eligible position. Bad and good are the pre-update counts for the realized command and pulse.
- `training`, `tables` and `trace` store the practice assignments, checkpoints, occupancy, and sampled full histories. A is acquisition. F12, X12 and M12 identify the first checkpoint futures, with analogous labels at 48. Pulse 2 marks a fatal debit.
- [Constructed paths](constructed.csv), [eligible matches](matching.csv.gz), [environment summaries](windows.csv), [panel contrasts](panels.csv), [intervals](intervals.csv), [survival counts](survival.csv) and [desktop data](dashboard.csv) are reproducible from the archives. Empty sensitivity fields in the matching file identify positions outside the restriction. Their contribution is zero in the corresponding fixed denominator.

## Reproduction

From the repository root, use Python 3 with NumPy and pandas. The archived run used Python 3.13, NumPy 1.26.4 and pandas 2.2.1. Keep Python assertions enabled.

```sh
D=experiments/15-reserve-trajectory
(cd "$D" && shasum -a 256 -c SHA256SUMS)
python3 "$D/audit_trace.py"
mkdir -p target/check15
python3 "$D/analyze.py" "$D/data" target/check15 > target/check15/README.md
for file in README.md constructed.csv dashboard.csv intervals.csv matching.csv.gz panels.csv survival.csv windows.csv
do
    cmp "$D/$file" "target/check15/$file" || exit 1
done
```

For a fresh deterministic run use new paths and allow about 4 GiB for raw and compressed outputs. The CLI creates the raw directory and refuses to overwrite an existing run.

```sh
cargo test --release --locked --offline --features desktop
cargo run --release --locked --offline --bin embodied-mind-rust -- --stage 15 --output target/repeat15
python3 "$D/pack.py" target/repeat15 target/repacked15
python3 "$D/audit_trace.py" target/repacked15
mkdir -p target/reanalysis15
python3 "$D/analyze.py" target/repacked15 target/reanalysis15 > target/reanalysis15/README.md
diff -u "$D/README.md" target/reanalysis15/README.md
```
