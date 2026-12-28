# Stage 16 verification record

The approval commit is e3875f8. The collection executable was built from e5fee62. All 128 controllers completed. The shared Stage 15 archive was left unchanged.

## Initial replay failure and resolution

The first independent verifier stopped on the payout assertion at line 199 of the original checker. The expected payout was 24 times the food indicator minus 12. The [Rust replay](../../research/src/trace.rs) retains this check.

The checker had parsed the scalar payout from the trace, then assigned a list to that same variable when reconstructing the history. The correction renamed the local list to `settlements` and retained the payout assertion. No collected records, treatment assignments, thresholds, engine code or learned values changed. Interpretation was suspended until the assertion passed throughout the trace sample.

Both complete runs of the corrected checker returned the same result.

```text
Verified 58,946,719 records in 38,404 histories on 256 roots.
```

## Other checks

- The independent life-record calculation recovered the primary paired estimate and both percentile endpoints to a tolerance of 1e−12.
- A second archive analysis reproduced all eight products byte for byte, including the separate descriptive breakdown. The exact commands are in [Reproduction](NOTES.md#reproduction).
- Hash comparison of the concatenated panel CSV contents and decompressed archives passed on 1,280 files in 46 shards. Temporary raw duplicates were removed after verification.
- The Rust release suite with the desktop feature passed 39 library and 13 desktop tests. Three existing full-study tests for Stages 11–13 were marked ignored and were left out. Formatting, Clippy with warnings denied and the release build passed.
- The bundled macOS executable matched the rebuilt release executable. Dashboard data, paired interval and survival monotonicity were tested programmatically. No visual inspection of the running window was performed.
