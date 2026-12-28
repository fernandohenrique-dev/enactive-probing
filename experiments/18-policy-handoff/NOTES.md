# Reproducing Stage 18

Run these commands from the repository root. Set `STUDY` to a fresh directory on the mounted external drive. The engine builds its world once per test root and evaluates every sequence on the same indexed draws. Training uses the Stage 17 simulator. Evaluation copies the live ordinary learner, physical history, reserve and tokens. The archived sample includes acquisition and the prefix once, followed by the traces for each continuation.

```sh
mkdir "$STUDY"
cargo test --release --locked
cargo build --release --locked
cargo build --release --locked --manifest-path research/Cargo.toml --target-dir target
target/release/embodied-mind-rust --stage 18 --output "$STUDY/raw"
target/release/research 18 pack "$STUDY/raw" "$STUDY/data"
target/release/research 18 analyze "$STUDY/data" "$STUDY/analysis"
target/release/research 18 primary "$STUDY/data" "$STUDY/analysis"
target/release/embodied-mind-rust --stage 18 --replay "$STUDY/raw" "$STUDY/visits"
target/release/research 18 visits "$STUDY/visits" "$STUDY/visit-summary"
```

Use a fresh destination for each command that writes a directory. The packer reads every compressed panel file back and compares its decompressed SHA-256 with the raw input before recording the compressed file's hash. The analysis accepts either raw or compressed panels. The independent primary check determines survival from the fatal attempt and lifetime, rebuilds the signed recognition numerator for every assigned pair, and compares each of the 128 panel contributions with the analysis.

## Reading the records

Each panel has 256 held-out roots and four resource settings per root. Prefix 0 uses cumulative experience (A). Prefix 1 uses recent experience (H). Context 0–3 is reversal and 4–7 is sham. Within each branch the low bit selects the surcharge and the next bit selects initial reserve. A checkpoint preference of −1 records an unavailable assay. A tie is 16 choices of the new marker out of 32. A first feedback time of zero means that no completed observation at the physical new marker has occurred in that window.

| Arm index | Timing policy after the boundary |
|---:|---|
| 0 | Original |
| 1 | Other family |
| 2 | Independent same family |
| 3 | Independent other family |
| 4 | Original table with other exposure input |
| 5 | Other table with original exposure input |
| 6, 7 | Original and other family with common starting resources |
| 8, 9 | Other family for the early or delayed 12-bout window |

Full-life sequences are 0–3. The shorter copies run through the +48 assay. Every arm produces an assignment and death record even when its prefix collapsed before the handoff. Short-copy lifetime columns describe observation through their stopping time. The viability criteria use only the full-life sequences.

| Panel file | Contents |
|---|---|
| training, tables | Practice root, assignment and outcome for each trained instance, followed in a separate file by all frozen row values and action counts |
| lives | Physical assignment, resource status, fatal attempt, lifetime and realized window costs |
| assays | Frozen preference, reserve, first completed new-site visit and cumulative observations, recommendations followed by feedback, accuracy and charges |
| first | First disagreement on shared history, full and restricted lookups for both readers, physical proposal and resources |
| late | All eligible uninterrupted states after 11 completed observations, with full and restricted recommendations |
| behavior | Four read-only recommendations on each available prefix and boundary state |
| trace | Complete sampled trajectories for the lowest held-out root in each physical direction per panel |

In replacement summaries, pair indices 0–3 compare original to cross-family, original to same-family replica, original to cross-family replica, and same-family to cross-family replica. Strata 0–7 denote all snapshots, either unsupported, both supported, neither tied, at least one tie, zero tokens, 1–16 tokens and 17–64 tokens. Raw preference is −1 for follow, 0 for a tie and +1 for redirect. Effective actions are 0 for follow and 1 for redirect. A forced follow can mask a difference in raw preferences.

In the interval table, score checkpoints 0–4 mean boundary, +12, +48, +256 and end. Ratios use summed panel numerators and denominators in each draw. The file includes conditional diagnostic rates with explicit support in the panel table. A missing conditional estimate is represented by NaN. The independent unit for all 10,000 bootstrap draws is the training panel.
