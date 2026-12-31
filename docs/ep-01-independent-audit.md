# EP-01 · Independent audit record

**2026-12-31 UTC · Findings accepted by the project owner · Historical supplement**

[Protocol v0.1](formal-verification-v0.1.md) · [Original pilot](../formal/README.md) · [Proposed verification revision](ep-01-verification-v0.2.md) · [Stage 22 v0.2](../experiments/22-controller-replacement-and-continued-exploration/DESIGN-v0.2.md)

The audit covered Git revision `60269b911fb1060fd574b2a8dd2d9e331b905cdbb7e363757b092bc20aa69f1b`. Fernando approved the original pilot. Codex produced the pilot and conducted a separate AI-assisted review using independent type checking and additional synthetic diagnostics. No independent human certification is claimed. This supplement records that review. Acceptance of the findings grants no approval for the proposed revisions.

| Decision | Audit result | Limit |
|---|---|---|
| Mathematical proof | **PASS** | The exact integer statement of EP01.reconcile |
| Executable correspondence | **PASS for the original synthetic inputs** | **HOLD** for broader claims about formula coverage, controller routing, denominators and study records |
| Experimental evidence | **PENDING** | No Stage 22 study took place |

## What was reproduced

The [audit declaration](../formal/Audit.lean) at `a0ee5e5` preceded the [proof](../formal/Proofs.lean) at `3e05a87`. The review rebuilt an isolated copy with Lean 4.37.1 and Rust 1.96.0. The clean audit passed, the missing theorem failed by name and the proof hole reached an otherwise successful Lean exit before rejection for `sorryAx`. The synthetic Rust controls reproduced their documented results.

Fresh kernel replay succeeded. Nanoda checked 368 declarations from the dependency export with only `propext` permitted. Removing that permission caused the expected rejection. The optional lean4lean checker could not read the compiled module or use the attempted export interface. The proof covers arbitrary signed integers. Its three equalities impose two independent reconciliation conditions.

The seven [input digests](../formal/receipts/inputs.sha256), five [receipt digests](../formal/receipts/SHA256SUMS), both retained downloads and the original run records matched. The new transcript matched after removing the original wrapper's compile-time line and normalizing times. The original 4.845792-second measurement included compilation and sampling. The review measured about 5.71 seconds with those steps. The setup directory later occupied 682,048 KiB compared with 696,460 KiB reported originally. The cause remains unresolved. Archive lengths and digests matched. Directory measurements depend on when and what was counted.

## Why the controls need revision

**Historical synthetic checks only.** Read the following tuples in the order (I, G, F, L, K).

| Synthetic input | Published formulas | Exchanged G and L |
|---|---|---|
| (−2, 3, 0, 1) | (5, 2, 1, 2, 3) | (5, 2, 1, 2, 3) |
| (−2, 3, 1, 0) | (5, 3, −1, 3, 2) | (5, 3, −1, 3, 2) |
| (0, 6, 1, 3) | (6, 1, 2, 3, 3) | (6, 3, 2, 1, 3) |

The first two rows were the original arithmetic cases. Both give G = L. A disposable copy exchanging the two formulas passed every behavioral check. Its checksum failed as expected. The third row and all four independent unit vectors distinguished the altered copy. The [original implementation](../formal/controls.rs) has the correct signs. A future incorrect implementation could survive the old test inputs.

The review also demonstrated that reversing all signs or doubling the common scale preserves reconciliation. A separate audit of eight controller tuples cannot establish which numerical record came from each controller. These limitations motivate the proposed checks on signed coefficients, physical provenance, assignment keys, denominators and complete online coverage.

## Evidence locator

The original external review directory is `EP01-review.tiizEtDR` under the project's verification archive. Its files remain separate from the Git pilot. The following SHA-256 digests identify the accepted record.

| External file | SHA-256 |
|---|---|
| `REVIEW.md` | `9f6a9bbaddbaf02c2ef18548b944b69b3ba2515be9e41f303b9d2b451ce0418f` |
| `review.sha256` | `b3f11a672a95043f5d456c8e61ee96f31e715bfd6bd88d1e82aa77eb0a4ea098` |

The 30 listed files include `custody.log`, `pilot/run.log`, `direct/nanoda.log`, `direct/noaxioms.log`, `diagnostic-swap/swap.log`, `diagnostic-swap/checksum.log` and `witness/basis.log`. The documentation review checked this manifest and its entries. No pilot was rerun for this revision. These hashes establish correspondence to the retained artifacts. They do not authenticate authorship or certify future executions.
