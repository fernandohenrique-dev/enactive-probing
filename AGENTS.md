# Working on Enactive Probing

- Use Rust for the engine, desktop app, experiments, analysis, compression, audits, reports and one-off project utilities. Keep the simulation engine independent of the archive tools.
- Write code, documentation, interface text and project communications in English.
- A proposed stage starts as a design for the project owner's written approval. Record that approval and any amendments in the design before implementation, fixtures or collection. Approval applies only to that stage.
- Keep the original prototype and published measurements intact. Rebuild into fresh directories. Preserve the assigned denominators, negative findings and the distinction between registered and exploratory comparisons.
- Keep large builds, temporary files and fresh runs on the configured external drive. Check that it is mounted before a large run. Keep machine-specific paths, local configuration and credentials out of version control.
- See [the archive tools](research/README.md) for validation commands.
- At the close of each completed stage, update the project README and stage documentation, verify the results and reviewed files, commit, then push the stage record to GitHub. Keep bulk archives on external storage and record their checksums and reproduction instructions in the repository.

## Evidence checks for new work

These checks apply equally to human and AI contributions. Use the existing design,
verification record and captions. Preserve prior approvals and published results.

1. **Before evaluation**, define each claim's unit, population, time, comparison
   direction, denominator, exclusions, uncertainty and safeguards. Identify the
   source of each input and the generator, seeds or stream allocation and purpose
   of any randomness. Distinguish fresh evaluation, reuse, replay and resampling.
   A fixed seed such as 42 is legitimate when declared. Investigate silent defaults.
2. **At generation**, keep fixtures and illustrations separate from study outputs.
   Label these in the source and on the exported image or table, including crops.
   Identify measured engine outcomes as simulation results. Label mixed panels
   separately. Never fill a missing input with a demonstration, remembered value,
   implicit zero or unapproved estimate. Preserve missingness and failed runs.
3. **Before reporting**, derive values with the Rust tools from verified records.
   Link the input revision, digest, table and row selection, command and display
   rounding. Check text, tables, figures and public summaries against that output.
   Preserve collapses, undefined ratios, negative outcomes and failed safeguards.
   Distinguish planned quantities, exploratory estimates and protected results.
4. **Check meaning independently.** For a central claim, reconstruct the mapping
   and estimate from lower-level records without the producer's selector or
   aggregation helper. Check that a deliberately mislabeled fixture fails.
   In a handoff, check actual table identity and history rule before the action.
   A permutation can preserve an exact contrast identity while changing its meaning.
5. **Separate proof from execution.** For a new exact identity or structural
   invariant used as a general guarantee, require a checked Lean 4 proof with
   explicit assumptions, pinned toolchain, theorem and proof check record. Reject
   proof holes and undeclared assumptions.
   Keep proofs separate from the Rust pipeline. Check the correspondence to actual
   cells, weights and arithmetic in Rust. Run simulation and inference in Rust.
   Report finite checks at their tested scope. A proof of a linear contrast does
   not cover ratio outcomes or interval endpoints.
6. **Before release**, record who produced and independently checked the claim,
   material AI assistance, evidence actually inspected or rerun, and open limits.
   An automated alert calls for review. Hold the affected claim on missing support
   or unresolved discrepancies. Preserve originals and link any dated correction.
   A second opinion alone cannot certify a result.
7. **Mutation testing.** Before relying on a critical verification control,
   demonstrate that it rejects a plausible error while unrelated invariants
   still hold. Specify the defect, expected rejection and invariants up front.
   Confirm that the unchanged case passes. In an isolated, labeled synthetic
   case or disposable copy, change one thing and rerun the same control with
   independent expectations held fixed. Never alter sealed originals.
   For example, in the proposed Stage 22 decomposition, swap the G and L
   formulas on inputs where G differs from L. Require the coefficient checks
   to detect the swap even though the sum G + F + L stays unchanged.
   An unrelated failure or a checksum mismatch alone cannot establish that
   a behavioral check caught the defect. Record the baseline, mutation,
   preserved invariants, expected and actual outcome in the verification record.
   If the mutation escapes or fails for the wrong reason, hold the affected
   claim, preserve the case and strengthen the control before relying on it.
   These tests add no study observations and grant no new authorization.
