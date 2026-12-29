# Stage 19 retrospective archive analysis

The standalone Rust research package reads the frozen Stage 18 files. Run from the repository root with `STAGE18` pointing to the existing study directory containing `data/` and `visits/`. Set `REVIEW` to a fresh directory name on the mounted external drive. The second command below that invokes the research binary audits the ledger from the first.

```sh
cargo build --release --offline --locked --manifest-path research/Cargo.toml --target-dir target
target/release/research 19 analyze "$STAGE18" "$REVIEW"
target/release/research 19 audit "$REVIEW"
target/release/research 19 report "$REVIEW"
```

The analysis checks the Stage 18 manifest and visit summaries against the repository versions. Inputs originate from Stage 18 implementation commit `d488940`. Verification stops on mismatched counts, joins, recorded proposals, assessable identical-evidence scores or numerical reconciliations. The sample of full traces comprises the lowest held-out root in each physical direction in each panel. Trace folding reads delivered observations, including observations on a leave. It checks proposals and stay decisions directly from ordinary counts. Availability includes survival, and comparison opportunities include repeated checkpoints and comparisons within a root.

## Output dictionary

All Stage 19 measures are exploratory. Prefix 0 is A, 1 is H, 2 pools them and 3 is the paired A-built effect minus the H-built effect. For inference, direction 0 means old physical marker A, direction 1 means old physical marker B and direction 2 pools both. Resource setting has the Stage 18 reserve and price coding. Arm indices follow the approved design. Labels such as 3-2 mean replacement minus comparator.

| Files | Meaning |
|---|---|
| inventory.csv, verified-visits/ | Input identity, compressed byte sizes and SHA-256; independent reaggregation of the existing visit ledgers |
| assignment-ledger.csv.gz | One world per assignment, prefix and arm. Retains initial and final assay values, survival, completed feedback, expenditure and resources. First disagreement is the absolute bout against arm 0, zero for no recorded event and −1 for the reference itself. |
| panel-totals.csv, intervals.csv | Additive panel counts, paired estimates, pointwise 95% intervals and count of undefined draws. R, S, U and Q are reported in percent, D and signed scores in points; differences use percentage points. In each draw Q divides pooled reversal switches by all switches. |
| status-transitions.csv | Sparse four-status cross-tab. Status 0 is death before the boundary assay, 1 initial tie, 2 initially strict new, 3 initially old then dead, 4 alive initially old with no completed alternative visit, 5 exposed and strict old, 6 exposed and tied, 7 a qualifying switch. Absent cells have zero count. |
| transitions.csv, panel-transitions.csv | Complete event (0 neither, 1 reversal only, 2 sham only, 3 both) and signed-score (−1, 0, +1) transitions. Row is comparator, column is replacement. Contributions are points per 100 assigned comparisons. Read R/S/U/D contributions on the event scale and signed contributions on the registered scale. |
| score-reconciliation.csv | Counts by prefix, arm, event pattern, registered signed score, event discrimination minus signed score, and opposite-world reason. Use the ledger flags for finer classifications. |
| first-disagreement.csv | Buckets 0, 1, 2 and 3 represent first disagreement at offsets 0–11, 12–47, none through cutoff while alive, and unavailable respectively. Change counts use the same paired outcome in each partition. Sum within one world. The archive supports arms 1, 2 and 3 against arm 0 for this study. Direct 3 versus 2 is unavailable. |
| encounters.csv | Totals by history, comparison, event transition and world, separately for comparator and replacement. Divide totals by cell count for within-cell means or by the assigned population for contributions. Divide initial-choice total by starting-alive count and first-feedback latency sum by completed-new count for conditional means. |
| baseline-resources.csv | Assigned counts and world-specific switch and discrimination changes by initial reserve bin (bounds 32, 64, 128), token bin (0, 1–16, 17–64) and original setting. Use the separate initial-availability flag in the ledger to distinguish a collapsed prefix from a live low-reserve prefix. |
| equal-exposure.csv, conditional-panels.csv, conditional-intervals.csv | Support, survival and descriptive comparisons for equal realized counts at the new site, ordinary and redirected separately, in each world and in both. The interval file uses the both-world classification; each group is reported with its complement. Conditional rates and contrasts use the supporting assignments in each resample. |
| verification.txt, ledger-audit.txt | Reconstruction and statistical checks, trace coverage and independent four-status-to-outcome accounting |

The paired bootstrap uses the archived 10,000 draw vectors of 128 panels. The files retain the support for conditional estimates. A draw with zero support makes its interval unavailable. The stage report is prepared for local review under the approval recorded in [the design](DESIGN.md).

[Exploratory reporting clarifications](CLARIFICATIONS.md) · [Read-only assessment of encounter spacing](TEMPORAL-OPPORTUNITY.md)

Run `target/release/research 19 clarify "$REVIEW" "$REVIEW/clarifications"` with a fresh destination to reconstruct the eight statuses and compute fixed-controller intervals from the archived panel totals.
