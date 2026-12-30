# EP-01 · Integer contrast reconciliation

**Local pilot for review.** [Protocol v0.1](../docs/formal-verification-v0.1.md) at `f7599f7`, approved statement `a0ee5e5`, tested source `3e05a87`. The Stage 22 proposal remains pending. No simulation, history reassignment, Stage 22 fixture or seed allocation took place.

| Decision | Scope | Result |
|---|---|---|
| Mathematical proof | [EP01.reconcile](Proofs.lean) for arbitrary signed integers | PASS · only `propext` |
| Rust correspondence | The eight synthetic controller lookups and signed contrasts below | PASS · synthetic scope only |
| Experimental evidence | Prospective assigned histories and outcomes | PENDING · no study claim |

## Why the identity alone is insufficient

For four EU minus EE effects on the same scale, the proof uses the cancellation rule `(y − x) + (z − y) = z − x`. It establishes `I = G + F + L`, `K = G + F` and `I − K = L` together. Real assignments would still require common support, matched weights and checked arithmetic. The statement covers neither interval endpoints nor ratios.

**Synthetic arithmetic control.** In arm order 0 to 3, the signed contributions are (−2, 3, 0, 1). Independent expected values for (I, G, F, L, K) are (5, 2, 1, 2, 3). Both builders' named lookups passed. Swapping the primed labels kept the arithmetic balanced but the mapping rejected four cells. Exchanging the two numerical positions instead preserves reconciliation and reverses F. The checker also rejected a wrong history reader with the correct table and a sign reversal of L alone. No result here estimates a controller advantage.

## Final measured run

The valid build took 2.251124 s and the valid audit 0.338751 s. The complete run took **4.845792 s**. The largest of 44 directory samples was 924 KiB. The completed directory occupied 932 KiB.

An initial measurement attempt stopped before any audit result because the shell could not append to an uncreated sample file under its no-overwrite setting. The retry created the log first in a new directory. A preliminary proof using `omega` passed with three permitted axioms. The final proof uses explicit integer equalities and reduces that set to `propext`. The frozen statement is unchanged. The reported run used a fresh directory and the final source.

## Reproduce the checks

Use a fresh checkout of the recorded source and these receipt files. Supply an existing writable directory on the mounted external volume as `PILOT_SCRATCH`. Confirm its identity and storage budget first. Use the pinned toolchain already installed, with no toolchain override. Start in `formal/`.

```sh
set -eu
shasum -a 256 -c receipts/inputs.sha256
(cd receipts && shasum -a 256 -c SHA256SUMS)
lean --version
lake --version
rustc --version
work=$(mktemp -d "${PILOT_SCRATCH:?set an absolute external scratch directory}/pilot.XXXXXXXX")
mkdir "$work/tmp"
export TMPDIR="$work/tmp"
rustfmt --edition 2024 --check verify.rs controls.rs
clippy-driver --edition=2024 -D warnings --emit=metadata verify.rs -o "$work/lint.rmeta"
rustc --edition=2024 -D warnings -C overflow-checks=yes verify.rs -o "$work/verify"
"$work/verify" "$work/cases" > "$work/run.log" 2>&1
cat "$work/run.log"
```

[The runner](verify.rs) embeds the checked source files, creates a fresh Lake package per case and runs `lake build` followed by `lake env lean Audit.lean`. [Audit.lean](Audit.lean) requires the frozen types and prints each theorem and its transitive axioms. The runner checks the expected names and permits only `propext`, `Classical.choice` and `Quot.sound`. For every target it renames the declaration in one isolated copy and replaces its proof with a hole in another. Both copies must build. The first audit must fail on the expected missing name. The second must exit successfully and then fail the axiom check specifically on `sorryAx`. The expected diagnostics in the [transcript](receipts/audit.txt) are part of the test. Compare types, axiom sets and outcomes on replay. Timings and log bytes can vary.

## Review and custody

Fernando approved the protocol and pilot. Codex implemented the proof and a separate synthetic Rust check, reviewed the frozen declarations against the protocol, inspected the axiom reports and ran both tools. The Rust check uses no engine code. There was no independent human audit of this implementation. The computational trust boundary includes the pinned Lean kernel, toolchain and reviewed sources. No workspace-wide regression or new study was run.

The [input hashes](receipts/inputs.sha256) bind the proof, audit, Lake files, runner and [synthetic controls](controls.rs). [Receipt hashes](receipts/SHA256SUMS) cover the transcript, input hashes, setup digests, timing and samples. Keep the scope of this receipt separate from any empirical decision.

## Measurement method

2026-12-30 UTC, Apple Silicon. The user-local [Lean 4.37.1](https://github.com/leanprover/lean4/releases/tag/v4.37.1) installation used [Elan 4.5.0](https://github.com/leanprover/elan/releases/tag/v4.5.0). Both Apple Silicon archives matched the release metadata by length and [SHA-256](receipts/downloads.sha256) before extraction. Shared setup is counted once per machine. The installed Elan directory occupied 3,423,840 KiB and external setup files occupied 696,460 KiB. Download times and extraction times are separate from the pilot.

The [resource record](receipts/resources.txt) includes device availability from `df -Pk`. Wall time includes compiling the Rust checker, clean and deliberately invalid cases, and sampler overhead. Formatting and standalone Clippy ran separately. The [samples](receipts/samples.txt) contain epoch seconds and allocated KiB from `du -sk` on the fresh external run directory, with a 0.10 s sleep between reads. The last sample preceded creation of the measurement summaries. Completed size includes those summaries. Sampling can miss transient files. Directory accounting excludes shared system caches and does not establish exclusive APFS allocation. The times are individual observations, unsuitable for comparing performance across projects.
