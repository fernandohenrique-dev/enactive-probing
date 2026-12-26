# Stage 13 · Site allocation explains most of the gain

[Approved design](DESIGN.md) · [Paired intervals, checks and audit tables](README.md) · [Archive checksums](SHA256SUMS)

**The primary criterion failed.** After reversal, targeting the less practiced command added **1.60 percentage points** over a site-balanced schedule with random commands (paired 95% interval **1.51 to 1.69**). The entire interval lies below the approved +5 point target and inside the ±5 point equivalence band. The smaller improvement was consistent in both directions. The joint reversal and sham claim therefore fails.

## Why the spatial control mattered

R always redirected a scheduled probe away from the ordinary proposal. Once the learner preferred the controlled site, R could keep sending practice elsewhere. S reserved 32 slots at each marker, even if the learner already preferred that marker. C used exactly those sites and favored the locally less practiced command. We scored the same physical command across all three policies, selected offline as the one R practiced less at the controlled marker in that branch.

| True reversal at the new marker | R | S | C |
| --- | ---: | ---: | ---: |
| Reference minority accuracy | 68.58% | 84.87% | 86.47% |
| Reference majority accuracy | 87.53% | 87.00% | 87.25% |
| Median visits to each policy’s less used command | 7 | 21 | 36 |
| Roots missing a command–pulse combination | 6,706 | 2 | 0 |
| Mean net energy during continuation | 7,202.47 | 5,998.66 | 6,342.14 |

S gained 16.29 points over R [16.07, 16.53]. C gained 17.89 over R [17.67, 18.12]. C added 45.23 mean minimum visits over S [42.25, 48.20]. The incremental accuracy gain was 1.62 points in A→B and 1.58 in B→A. Their difference was 0.04 [−0.15, 0.22]. Directional equivalence and success against a +5 point target answer separate questions.

Using each policy’s own final minority, C gained 1.83 points over S [1.73, 1.94]. Freezing the rank at acquisition gave 0.79 [0.73, 0.85]. The magnitude depends on how underuse is defined. The final R ranking is trajectory-dependent and unavailable to the online policy.

## Sham resolved under both schedules

R replicated the original shortfall. Its active-minus-shuffled gap H was 4.32 points [4.22, 4.42]. In sham, 17,920 R histories lacked a command at old. No S or C history lacked one. The fraction of labels changed by permutation rose from 0.05% in R to 2.81% in S and 5.17% in C.

| Sham at old | S versus R | C versus R |
| --- | ---: | ---: |
| Active accuracy change | +18.37 | +18.70 |
| Shuffled accuracy change | −13.71 | −13.39 |
| Change in H | +32.08 | +32.09 |
| Active reference minority gain | +36.79 | +37.41 |

H reached 36.40 [36.30, 36.51] under S and 36.41 [36.30, 36.52] under C. Both active gains cleared zero and both minority gains cleared +5. Both physical commands cleared chance. The improvement in H combined better active performance with a weaker shuffled observer. The latter alone cannot explain it.

**Command targeting did not uniquely resolve sham.** C minus S was +0.62 [0.57, 0.68] on the minority and +0.01 [−0.07, 0.09] on H. The active and shuffled changes were +0.33 and +0.32. The additional sham attribution criteria failed.

## What the improved test scores cost

Every continuation spent exactly 8,192 energy units on probes. In true reversal, C earned 860.33 fewer net units on average than R during learning. S earned 1,203.81 fewer. These are descriptive differences in realized payoffs. Frozen accuracy measures later decisions with equal command frequencies. It does not measure energy accumulated while acquiring that experience.

Relative to R, C lost 0.28 points on the majority after reversal [−0.32, −0.24] and 0.24 points on true-minus-sham retained switching [−0.30, −0.18]. Both losses stayed inside the prespecified noninferiority margin. S also passed retention. All six shadow-site H intervals were inside ±5. A passive copy with correct labels reproduced the active learner throughout. The experiment supports a role for how practice is distributed in this tabular learner. It leaves personal authorship and transfer to unseen command rules open.

## Protocol and verification

Written approval was recorded in `e1eef04` before implementation in `09a0882`. The engine uses one acquisition per root. Continuations inherit the same learner, observer counts, acquisition permutation and stream positions. The reference uses the Stage 12 random scheduler. S and C share the physical order drawn from a separate SplitMix64 stream keyed by the root XOR `0x7842c6bae2500931`. C sums observations over both pulse values and both outcomes before comparing the command counts. Ties use the same fair draw as R and S. The policy never sees assay ranks. M4 remains a [historical reference](../07-active-probing/README.md).

Roots 140000–172767 are disjoint from prior experimental cohorts. Two root numbers also occur in older Stage 12 software tests. Root 150001 previously tested the random trajectory at polarity 0 and has polarity 1 here. Root 150002 previously supplied scenes for a synthetic empty-cell fixture at polarity 1 and has polarity 0 here. These fixtures can share random draws with this cohort. Neither contributed Stage 12 research observations. Both remain in the approved denominator. New Stage 13 fork fixtures use 900001–900008.

The Rust fixtures compare R with the Stage 12 entry point, check the common initial snapshots and shared online draws, and reconstruct scheduled choices from past visits. Earlier tests compare the random donor with Stage 11 and check replay independence, marker symmetry and empty cells. During simulation the labelled copy must match every updated table, all matched reads and free-choice summaries. The frozen bank borrows the learner immutably. Every controlled-site blind score must equal 50%. Inverted accuracy complements aligned accuracy by construction at these sites.

The [analysis](analyze.py) checks all 2,949,120 summary rows, including root order, assignment, shared acquisition, shuffle marginals, copy equality and calibration. It checks all 12,582,912 scheduled slots against their proposals, offsets, fair draws, paired sites and pre-probe counts. The 64-root trace audit independently reconstructs active, replay and blind tables, checks sampled slot counts against the history, verifies matched decisions from the stored tables, and compares shared world and assay draws across policies. Each of the four direction-by-polarity cells contributes 8,192 roots to every bootstrap draw. The 10,000 draws use PCG64 seed 132014 and linear percentile interpolation. Supporting intervals are pointwise.

## Archive guide

| Policy | All checkpoints | Sampled online history | Sampled matched tests |
| --- | --- | --- | --- |
| R | [Scores](R-scores.csv.gz) | [Online](R-online.csv.gz) | [Matched](R-matched.csv.gz) |
| S | [Scores](S-scores.csv.gz) | [Online](S-online.csv.gz) | [Matched](S-matched.csv.gz) |
| C | [Scores](C-scores.csv.gz) | [Online](C-online.csv.gz) | [Matched](C-matched.csv.gz) |

The three exports repeat the same acquisition for ease of verification. Each policy has 30 rows per root in the [Stage 12 schema](../12-command-and-pulse/NOTES.md#verification-and-archives). The first two rows are the original old and new markers. Seven checkpoints per continuation follow, with old and new rows at each checkpoint. Branch 1 is true reversal and branch 2 is sham. A is marker 0 and B is marker 1. Each trace export covers the lowest 32 roots per direction. The trigger named Random denotes the random scheduled time, including when C assigns the command deterministically.

The [schedule ledger](slots.csv.gz) has one row per policy, branch and root. The four change fields partition the 64 slots. A and B count scheduled executions. Ties count equal command frequencies at the executed marker before the slot. Food, stay, leave and net energy refer to the 4,096 online bouts. Each space-separated slot uses the format `bout.proposal.execution.count0.count1`. Both pairs encode marker followed by command. For example, `57.10.01.0.1` means the proposal was B0, execution was A1 and prior counts at A were zero and one. Both components changed. The count comparison constrains C only.

## Reproduction

Use Rust 2024, Python 3 and NumPy. From the repository root, verify the archived run and reproduce the interval report with the following commands.

```sh
D=experiments/13-command-coverage
python3 "$D/analyze.py" > target-report13.md
diff -u "$D/README.md" target-report13.md
```

For a fresh run choose a new output directory. The [collector](collect.py) splits the CLI streams by policy. It refuses to overwrite a directory. The two trace exports repeat the deterministic simulation for the audit sample only.

```sh
cargo test --release --locked --features desktop -- --include-ignored
cargo build --release --locked --bin embodied-mind-rust
python3 "$D/collect.py" target/new-stage13
python3 "$D/analyze.py" target/new-stage13 > target/new-stage13/report.md
diff -u "$D/README.md" target/new-stage13/report.md
```

For a single root use `--stage 13 --acquisition --trace-seed 140000` or replace `--acquisition` with `--diagnostics` for frozen matched decisions. Summary mode always includes every root. In the combined summary stream the ledger fields appear only on the final old-marker row of each continuation.
