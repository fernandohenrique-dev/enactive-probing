# EP-01 · Verification revision v0.2

**Written approval recorded · Isolated EP-01 synthetic implementation and verification only**

Fernando approved the verification revision at `9740d1ddb7e25c65a8b2dfb0b62dee45b25648ca631b4f510c9ad57a1611a65d`. Preserve the original proof, sources and receipts. This authorization includes the synthetic mutation suite and explicit comparisons with inherited inference behavior. The separate Stage 22 correspondence section remains gated. No study implementation, allocation, benchmarking, collection or push is authorized.

**Additional synthetic controls fixed before execution.** Compare the inherited Stage 21 interval and verdict functions against literal expectations. Use deterministic panel selections with complete support, a missing draw, all draws missing and zero observed support. A missing draw must suppress the proposed interval even if the inherited filter returns finite limits. Keep the undefined count and any supported point estimate. Reject an interval computed after silently dropping unsupported draws. At margin 0.5, require [+0.10, +0.30] to be both directionally positive and practically equivalent, without practical superiority. Reject loss of either flag and a false superiority flag while preserving the input bounds. Retain exact-boundary checks. These are isolated compatibility tests, without any change to historical inference.

[Accepted independent audit](ep-01-independent-audit.md) · [Approved pilot protocol](formal-verification-v0.1.md) · [Stage 22 design v0.2](../experiments/22-controller-replacement-and-continued-exploration/DESIGN-v0.2.md) · [Project evidence rules](../AGENTS.md#evidence-checks-for-new-work)

## Scope and decisions

This revision strengthens executable verification for EP-01. It preserves the approved v0.1 procedure, statement, proof, source and receipts. The requirements below are prospective. Written approval must identify the revision and scope before any implementation or synthetic runs. Approval for synthetic verification alone cannot authorize Stage 22, training, allocation, collection or publication.

| Decision | Existing evidence | What a future verifier must establish |
|---|---|---|
| Mathematical proof | PASS at `60269b9` for [EP01.reconcile](../formal/Proofs.lean) | The reviewed [type](../formal/Audit.lean), proof, pinned toolchain and transitive assumptions still match. |
| Executable correspondence | PASS only for the original pilot inputs. Broader use remains on HOLD. | Independent signed outputs, units and expected failures in the synthetic suite. Application to a study additionally requires verified identity, coverage and arithmetic on its particular records. |
| Experimental evidence | PENDING | A separately approved study, verified assignments and draws, uncertainty, decision flags and safeguards. |

Keep each decision separate in the receipt. A synthetic pass grants no empirical claim. A failed safeguard remains a scientific result even when verification passes. A verification failure places the affected claim on hold.

The theorem takes any four signed integers and makes no claim about their provenance. Reuse the original proof under the v0.1 recheck rules. Record the actual toolchain, reviewed target list, type, dependencies and log digests. Retain the missing-theorem and proof-hole controls with their original rejection reasons. Reopen proof review if the statement, dependencies or trust boundary changes. Keep Lean separate from Rust simulation and inference. The finite checks below do not extend the theorem to controller behavior, mortality partitions, ratios or confidence limits.

## Signed arithmetic specification

Fix a builder, endpoint, horizon, units and matched population. Use arms 0 through 3 in order of original same family, original opposite family, independent same family and independent opposite family. Form each d from EU **minus** EE. For discrimination first subtract the sham switch indicator from the reversal switch indicator for the same assignment. Retain the independent world scores when one twin dies.

Derive the five outputs separately from the named cells. Use checked signed integer arithmetic throughout, including weighted products and scaling. Block overflow, truncation and undefined denominators.

| Output order | I | G | F | L | K |
|---|---|---|---|---|---|
| Direct definition | d₁ − d₀ | d₂ − d₀ | d₃ − d₂ | d₁ − d₃ | d₃ − d₀ |

Require **I = G + F + L**, **K = G + F** and **I − K = L** exactly, after independently comparing each direct output to its expected value. Check each builder, matched set, panel, pooled result, A-built minus H-built difference and paired resample where applicable. Keep independent output comparisons visible even if a reconciliation also fails.

### Synthetic expectations for review

These are stipulated checks, with no experimental observations or execution results. Each basis row supplies a separate signed coefficient column. Freeze the expected integers below independently of the formulas being checked. The verifier must not call the producer's selector, coefficient generator, aggregation helper or reconciliation routine to derive its expectations.

| Synthetic input (d₀, d₁, d₂, d₃) | I | G | F | L | K |
|---|---:|---:|---:|---:|---:|
| e₀ = (1, 0, 0, 0) | −1 | −1 | 0 | 0 | −1 |
| e₁ = (0, 1, 0, 0) | 1 | 0 | 0 | 1 | 0 |
| e₂ = (0, 0, 1, 0) | 0 | 1 | −1 | 0 | 0 |
| e₃ = (0, 0, 0, 1) | 0 | 0 | 1 | −1 | 1 |
| M1 = (−2, 7, 3, −1) | **9** | **5** | **−4** | **8** | **1** |
| M2 = (5, −8, −2, 2) | −13 | −7 | 4 | −10 | −3 |

Compare all 20 basis entries, including zeros, with an individual outcome per vector. Both mixed examples have five nonzero, distinguishable outputs. Compare the complete signed tuples. Retain the original pilot cases and the audit's (0, 6, 1, 3) witness as regressions. Exercise the actual reporting path as well as the arithmetic before display rounding.

**Synthetic scale check.** Treat M1 and M2 as integer totals for two synthetic builders of 20 assigned pairs each. For I, require +45 and −65 points by builder, −10 pooled and +110 for the first builder minus the second. Check the actual integer numerators, common unit, factor of 100 and the respective denominators 20, 20, 40 and 20. A simultaneous error in numerator and divisor can leave a ratio unchanged. Compare both operands separately before cross-multiplication.

## Mutation requirements

After approval, run an unchanged positive case first. In a disposable, explicitly synthetic copy introduce one specified change at a time. Keep the expected data, signed reference values and control under test fixed. Rerun the same check. Verify the listed invariants and identify the targeted rejection even if other checks also fail. A hash mismatch, unexpected compiler error, unrelated panic or unrelated failed identity alone earns no credit. Keep the original and first failing artifacts separate.

| Isolated synthetic change | What must still agree | Required rejection |
|---|---|---|
| Exchange each pair of the five formulas in turn, including G and L | Input cells and multiset of outputs. G ↔ L also preserves G + F + L. | Name the two wrong coefficient rows and both mixed-case mismatches. For M1 the G ↔ L result is (9, 8, −4, 5, 1). |
| Reverse all five signs | All three identities and magnitudes | Signed basis and mixed-case outputs |
| Reverse EU and EE upstream, then separately reversal and sham | Same underlying cases and balanced equations | Independent named operand order at the changed subtraction |
| Negate L alone | K = G + F | L sign and the two identities involving L |
| Multiply every effect by two | All identities and signs | Exact coefficients or the reported scale, at the point changed |
| Use N for the pooled sum, 2N for a builder difference, survivor count, or omit the 4,096 lifetime divisor, each separately | Raw matched counts and contrast identities | Named endpoint denominator and units, even for zero effects |
| Double both numerator and denominator | Reported fraction | Independent raw totals and assigned support |
| Swap primed tuples, exchange numerical contributions under intact labels, or use a different frozen table under the correct label | Preserve arithmetic reconciliation and, for the table case, equal recommended actions | The specific mapping, contribution join or actual table identity |
| Use a wrong reader, invalid index or wrong observation window | Keep table fixed and include cases with identical actions | Reader identity or independently reconstructed exposure before action comparison |

### Study correspondence required for Stage 22

Apply this section only under separate study authorization. The [Stage 22 verification section](../experiments/22-controller-replacement-and-continued-exploration/DESIGN-v0.2.md#validation-protocol-after-written-approval) defines the keys, observation ledger, coverage and recorded evidence. Require the following additional synthetic controls before prospective collection. None add scientific comparisons.

| Isolated synthetic change | Preserved check | Required rejection |
|---|---|---|
| Omit an assigned collapse with zero switch credit | Switch numerator | Missing expected life, even if the reported denominator is unchanged |
| Duplicate a valid key | All original rows present | Multiplicity other than one |
| Replace one row with another existing key | Total row count | Duplicate and missing key |
| Substitute an unassigned key in the same stratum | Total count, uniqueness and stratum balance | Unexpected and absent keys |
| Exchange records between two assigned keys while retaining labels | Full key set and marginal totals | Physical lineage or reconstructed contribution mismatch |
| Pair reversal with another assignment's sham twin | World totals and marginal switch rates | Twin identity and common prefix |
| Omit one live check, duplicate it, or count a dead position as checked | Keep life totals unchanged. Also test an omission compensated by a duplicate. | Specific missing, repeated or unavailable lookup key |
| Transfer one bootstrap occurrence between panels for one contrast | Draw length and total weight | Panel multiplicity mismatch for that draw and contrast |
| Use the same wrong multiplicities for all contrasts | Internal pairing and arithmetic | Disagreement with independently regenerated draws |
| Permute panel order within a draw | Multiplicities and estimates | Ordered draw receipt mismatch, recorded as a provenance discrepancy |
| Treat directional positivity as practical superiority, or allow a late recovery to clear a failed safeguard | Identical numerical intervals | Independent decision flags and first missed criterion |

## Acceptance record

For every case retain the scope, revision, sources and digests, command, tool versions, exit, unchanged baseline, one defect, fixed expectations, observed values, preserved invariants, expected and observed rejection, and first discrepant key or coefficient. Require an explicit result for each required case. Missing evidence, an escaping mutation or rejection for the wrong reason puts the affected verification on HOLD. Preserve the first failure, correct only under authorization and recheck the affected scope in a fresh directory.

Record the producer and reviewer, material AI involvement, independence limits, checks inspected versus rerun and the permitted claim. Keep original receipts immutable. This approval covers only the isolated synthetic suite. Actual study correspondence and all prospective outcomes remain pending separate written authorization.
