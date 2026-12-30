# Formal Verification Protocol v0.1 · Enactive Probing

**Approved by Fernando · Formal Verification Protocol v0.1 · EP-01 pilot only**

Written approval covers the protocol at `f7599f74787591d1f2e14b2e3efb10309636b66c55a4929c242b6e31d7218fe2`, installation of Lean 4, the first proof pilot, synthetic negative controls and measurement of elapsed time and storage. The [audit declarations](../formal/Audit.lean) fix the required types before proof development. Stage 22 remains proposed and requires separate written approval. No publication is authorized.

This proposal applies the [evidence rules](../AGENTS.md#evidence-checks-for-new-work) to a mathematical guarantee. The [Stage 22 proposal](../experiments/22-controller-replacement-and-continued-exploration/DESIGN.md) at `768c642` supplies a worked specification. Its publication leaves the written approval requirement in force. No new training, allocation, fixture, retrospective subgroup analysis or simulation is part of this document.

## First pilot · EP-01 · Does the decomposition reconcile?

### Proposed statement

Use one endpoint, matched assignment set, builder, weighting rule and time horizon. For each relative arm, let `dᵢ` be the EU outcome minus the EE outcome. EE limits redirect permission throughout the window. EU opens it after the first completed alternative observation. The incoming controller already acts from the boundary in both arms.

The first letter names the builder. A prime marks an independently trained incoming table.

| Relative arm | A history | H history | Role |
|---|---|---|---|
| 0 | AA | HH | Continue |
| 1 | AH | HA | Original cross-family |
| 2 | AA′ | HH′ | Independent same-family |
| 3 | AH′ | HA′ | Independent cross-family |

For **all four signed integers** `d₀, d₁, d₂, d₃`, define each term directly from its two cells. Use integer contributions before rounding, clearing the same positive denominator and any common factor of two. Keep subtraction signed.

For discrimination, write `x = reversal switch indicator − sham switch indicator` for one assigned pair at +48 under the proposed switch rule. Use `dᵢ = Σ(xᵢ,EU − xᵢ,EE)` over the same N assignments. The effect in percentage points is `100 dᵢ / N`. For two equally weighted builders with the same N, sum their integer contrasts before scaling by `100 / (2N)`. If support differs, stop and explain the discrepancy. Never repair it by dropping an assignment.

| Quantity | Definition |
|---|---|
| Original crossover amplification I | d₁ − d₀ |
| Independent replacement within family G | d₂ − d₀ |
| Additional family change F | d₃ − d₂ |
| Original versus independent instance L | d₁ − d₃ |
| Independent cross-family amplification K | d₃ − d₀ |

**Proof obligation.** Establish `I = G + F + L`, `K = G + F` and `I − K = L` simultaneously. No premise about the direction or size of any effect is allowed. Defining I by adding the other terms would make the first test circular.

### Where the proof can miss a scientific error

A consistent swap of arms 2 and 3 preserves the equations. It can reverse the sign of F. The proof therefore cannot determine whether the controller names are correct.

- **Mapping check.** Derive the eight cells above without calling the [engine selector](../src/probing/discovery/revisit/pulse/viability/trajectory/attribution/maintenance/handoff.rs). Check table and history reader before checking the action. A, H, A′ and H′ require respective (table, reader) pairs (0,0), (1,1), (2,0) and (3,1). A′ keeps cumulative exposure and H′ keeps the recent window.
- **Proposed synthetic controls.** Accept a correct mapping. Swap the two primed labels consistently while holding the numbers fixed. Require the identity check to succeed and the mapping check to fail, even if the two policies choose the same action. Separately reverse the sign of a nonzero L in the reported output only. Require arithmetic rejection.
- **Future authorized Rust check.** Reconstruct from assigned records, retain deaths and missed contacts, check unique keys, common weights, positive denominators and overflow before comparing exact integers. Reconcile at each matched set, builder, panel, pool, builder difference and paired bootstrap draw. Use the same draw across terms. A broken mapping or arithmetic mismatch blocks the affected result.

**Scope.** The identities do not imply that any controller helps or that viability safeguards pass. The switch fraction `Q = R/(R+S)` has changing support and is undefined at zero total switches. Keep it outside this linear comparison. Estimate interval endpoints independently for each contrast. Never add endpoints to infer another interval. See the [archive tools](../research/README.md) for the separation between the engine and the reader.

A later candidate is conservation of the assigned population across mutually exclusive death phases and survivors. That requires a separate statement covering the trigger, fatal debit and fatal settlement.

## How to evaluate a claim

Keep three decisions separate. A failed check places the affected claim on hold. Preserve the first discrepancy and the inputs needed to reproduce it.

| Decision | What the reviewer must establish | What may be reported |
|---|---|---|
| Mathematical proof | Lean checks the exact statement under the listed assumptions. The statement matches the intended question. | The stated implication, with its domain and assumptions. |
| Correspondence to Rust | An independent reader maps the named inputs to the actual operands and checks arithmetic, support and deliberately corrupted cases. | Agreement for the specified implementation and checked records. |
| Experimental evidence | The governing protocol's authorization, controls, denominators and interpretation rules hold. | The measured effect and its limits under that protocol. |

A theorem can stand alone. Applying it to an experimental claim requires all three decisions. A missing proof limits the claim to the finite checks actually performed. Existing study stop rules still apply. A new proof cannot upgrade an exploratory result or reverse a failed safeguard.

## Proposed proof procedure

1. **Freeze the statement first.** Give it a stable ID and list the domain, quantifiers, hypotheses, conclusion and a case that would expose a mistaken formulation. A reviewer checks the statement against the approved definitions before reading the proof. Reject circular premises, impossible assumptions and hidden exclusions.
2. **Isolate the build.** After separate approval, use a repository-local `formal/` Lake package and the Lean 4 standard distribution for the pilot. Pin an exact release in [`lean-toolchain`](https://lean-lang.org/doc/reference/latest/Build-Tools-and-Distribution/Managing-Toolchains-with-Elan/). Track `lakefile.toml`, `lake-manifest.json`, theorem sources and an audit file. Keep `.lake/` outside version control. Cargo and the experiment must run without Lean. No dependency on another research repository.
3. **Reproduce in a fresh directory.** Check storage and toolchain availability first. Record setup bytes, peak temporary bytes, elapsed time and actual tool versions. With pinned inputs already available, run [`lake build`](https://lean-lang.org/doc/reference/latest/Build-Tools-and-Distribution/Lake/) and `lake env lean Audit.lean` from the package root. The proposed audit imports every target, checks its type against the frozen statement and requests `#print axioms` for each named theorem.
4. **Inspect the audit.** Require the complete expected theorem list and both successful exits. Compare types and inspect transitive assumptions following [Lean's proof validation guide](https://lean-lang.org/doc/reference/latest/ValidatingProofs/). Prefer no axioms. Allow only `propext`, `Classical.choice` and `Quot.sound` when recorded. Block missing results, placeholders, `sorryAx`, unchecked custom axioms and native-computation trust shortcuts. Test the review procedure with an omitted theorem and a proof hole in isolated invalid copies.
5. **Check the correspondence independently.** Derive the mapping from the protocol before inspecting the producer's labels. Use a separate Rust path, include a valid control and require rejection of the specific wrong case below for the intended reason. An unrelated failure does not count. Keep synthetic cases out of study evidence.

## Review record and stopping point

Use the existing verification record or a separate dated supplement for frozen work. Keep these fields together for each claim.

- **Identity** — claim ID, protocol revision, statement, assumptions, units and source revision.
- **Proof** — proof revision and digest, toolchain and manifest identities, exact commands, exits, theorem types, axiom output and log digest.
- **Correspondence** — named operand sources, input manifest, independent Rust revision, checked scope, equality rule, control expectations and actual outcomes.
- **Decision** — record proof, correspondence and evidence separately as `PENDING`, `PASS` or `HOLD`. Identify producer, reviewer, material AI assistance, inspected versus rerun evidence, unresolved issues and the permitted wording.

Recheck the affected decisions when the statement, assumptions, compiler, mapping, data or implementation changes. Keep earlier receipts intact. Preserve the first pilot's results separately from this protocol.
