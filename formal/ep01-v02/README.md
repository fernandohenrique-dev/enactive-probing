# EP-01 v0.2 · Isolated synthetic verification

**2026-12-31 UTC · Local review** · [Approved scope](../../docs/ep-01-verification-v0.2.md) · [Original pilot](../README.md) · [Independent audit](../../docs/ep-01-independent-audit.md) · [Stage 22 proposal](../../experiments/22-controller-replacement-and-continued-exploration/DESIGN-v0.2.md)

Fernando approved the synthetic revision at `9740d1d`. The approval and supplemental compatibility tests were recorded at `3a7ab49` before implementation. Both verification directories used Git source `6302bad`. Codex implemented the Rust suite, reviewed the statement and expected outputs against the approved specification, ran the checks and inspected the receipts. Independence here concerns separate calculations and fixed expectations. The same AI produced and reviewed this work. Independent human certification remains outstanding.

| Decision | Result | Boundary |
|---|---|---|
| Mathematical proof | **PASS** | Unchanged [EP01.reconcile](../Proofs.lean), arbitrary signed integers, transitive axiom `propext` only |
| Executable correspondence | **PASS for the isolated synthetic suite** | All applicable baseline and mutation checks returned their required outcomes. Broader correspondence remains on **HOLD**. |
| Experimental evidence | **PENDING** | No experimental observations, inference on study records or scientific decision |

**Stage 22 still requires separate written approval.** Its assignment and twin checks, collapse accounting, online coverage, sampled reconstruction, panel multiplicities and full decision and safeguard controls remain unexecuted. No Stage 22 implementation, allocation, benchmarking or collection took place. All historical measurements, failed safeguards and subgroup restrictions stand.

## What changed in the evidence

The original two arithmetic examples had equal G and L. The revised verifier caught an exchange in the **formula source** on the first basis vector. On e₀ it expected (−1, −1, 0, 0, −1) and received (−1, 0, 0, −1, −1). The disposable copy compiled and exited 101 on that precise coefficient mismatch. The [first rejection](receipts/first-rejection.log), [repeat](receipts/rejection.log) and [mutation digest and exit](receipts/status.txt) preserve the failure independently of checksum enforcement.

The [full synthetic transcript](receipts/synthetic.log) records the unchanged cases, expected and observed values, first affected rows or cells, and preserved checks. Each injected defect uses a fresh value with fixed expectations. The suite exits successfully only after the expected rejections. No seed, random draw generator, training or engine code enters these checks.

| Synthetic check | What passed |
|---|---|
| [Signed coefficients](arithmetic.rs) | Parsed the named integer export in I, G, F, L, K order. All 20 basis entries, both mixed tuples and three regressions agreed with literals. M1 gave (9, 5, −4, 8, 1) and M2 gave (−13, −7, 4, −10, −3). |
| Formula mutations | Each of the ten pair exchanges before export identified both incorrect rows on the basis and on each mixed case. G ↔ L gave (9, 8, −4, 5, 1) on M1 while preserving the sum. G ↔ F, global reversal and doubling even preserved all three identities. Negating L alone broke exactly the two expected identities. |
| [Scale and support](scale.rs) | I gave +45, −65, −10 pooled and +110 difference in points with assigned divisors 20, 20, 40 and 20. Detected pooled N, difference 2N, survivors, missing lifetime divisor 4,096, doubled scale and doubled numerator with doubled support. Zero effects still exposed wrong support and lifetime units. Rejected nonpositive support and overflowing products. Preserved 100/3 exactly. |
| [Named operands and linkage](linkage.rs) | Both global upstream reversals reconciled. The verifier localized each to EU − EE or reversal − sham in all eight cells. It rejected four swapped primed identities, two misplaced contributions with intact labels, substituted table bytes, a wrong reader, invalid reader and table indices, and a 12-observation window in place of 11. All action recommendations stayed equal. |

The linkage check uses fixed builder and arm positions, independent index arithmetic, named counts and a synthetic physical marker history. Site 1 occurs eight times, most recently twelve observations back. Tiny two-row tables and static counts exercise the distinctions only. They give no evidence of routing or coverage on live controllers. The Lean theorem addresses integer cancellation alone. In particular, separate practical equivalence of F and L cannot establish a majority share for G. The [interpretation limit](../../experiments/22-controller-replacement-and-continued-exploration/DESIGN-v0.2.md#interpretation-order) preserves the original hypotheses, margins and 202 protected intervals.

## Compatibility with inherited inference

[Isolated checks](inference.rs) compiled verbatim excerpts of the [historical helpers](../../research/src/contact/inference.rs). The synthetic Q examples use two panels, three literal selections with replacement, and the inherited pointwise 95% limits. Counts and ordered indices appear in the transcript. The strict comparison tracks every unsupported draw before the inherited filter runs.

| Synthetic support | Q point (%) | Undefined draws | Inherited limits (%) | Required limits (%) |
|---|---:|---:|---|---|
| Complete | 50 | 0/3 | [26.25, 73.75] | [26.25, 73.75] |
| Partial | 25 | 1/3 | [25, 25] | Withheld |
| All selections unsupported, observed support positive | 25 | 3/3 | Undefined | Withheld |
| Zero observed support | Undefined | 3/3 | Undefined | Withheld |

The partial case demonstrates why reusing the finite-only filter would permit an unsupported interval. Reinserting that interval with the correct point and missing count failed the check.

At a 0.5-point margin the historical verdict for [+0.10, +0.30] was `small`. Separate checks returned **directionally positive, practically equivalent, and below the criterion for practical superiority**. Dropping either true flag or asserting superiority failed. Bounds touching zero or either practical threshold failed the corresponding strict comparison. These checks exercise the positive-direction flags requested for this revision. They leave historical inference unchanged and do not evaluate the proposed simultaneous interval family.

## Receipts and reproduction

[First run](receipts/first-run.log) · [First Lean audit](receipts/first-lean-and-pilot.log) · [Measured replay](receipts/run.log) · [Replay Lean audit](receipts/lean-and-pilot.log) · [Inputs](receipts/inputs.sha256) · [Excerpts](receipts/excerpts.sha256) · [Receipt hashes](receipts/SHA256SUMS)

Both Lean transcripts matched the original after omitting its compile-time line and normalizing timings. Both invalid copies built. The missing target failed by name with audit exit 1. The proof hole had audit exit 0 and was rejected for `sorryAx`. The historical Rust controls passed. No new external kernel check or software installation was performed. The pinned Lean distribution, compiler and checked sources remain part of the trust boundary.

Rust formatting and Clippy passed. Overflow checks were enabled in both Rust builds. The two builds in each of two fresh external directories emitted identical synthetic logs. One shared copy is retained. The [measured replay](receipts/resources.txt) took 7.13 seconds, including the invalid source copy. The largest of [62 samples](receipts/samples.txt) was 3,300 KiB and the completed replay occupied 3,308 KiB. Directory sampling can miss transient files and excludes shared caches. These figures describe the verification tools only.

Run the following from the repository root in zsh with an absolute, writable `PILOT_SCRATCH` on the verified external volume and the recorded Lean, Lake and Rust tools already on PATH. The recipe combines the original commands with the receipt comparisons. Time, thread identifiers and sampled sizes may vary. Preserve any unexpected failure in its fresh directory.

```zsh
set -eu
set -o pipefail
set -C
receipts="$PWD/formal/ep01-v02/receipts"
(cd "$receipts" && shasum -a 256 -c SHA256SUMS)
shasum -a 256 -c "$receipts/inputs.sha256"
W=$(mktemp -d "${PILOT_SCRATCH:?set an absolute external directory}/EP01-v02.XXXXXXXX")
mkdir "$W/cache" "$W/tmp"
export TMPDIR="$W/tmp" XDG_CACHE_HOME="$W/cache"
unset LEAN_PATH LEAN_SRC_PATH LEAN_SYSROOT ELAN_TOOLCHAIN
normalize_ep01_log() {
  sed -E '/^compile_seconds=/d;s/seconds=[0-9.]+/TIME/g;s/\([0-9.]+m?s\)/(TIME)/g' "$1"
}
reproduce_ep01() {
  (
    work="$W/$1"
    rev=6302badf140b84902938861281d905afe7687e360b3fde2f9545a33119644105
    mkdir "$work" "$work/src" "$work/tmp"
    git archive "$rev" -- formal research/src/contact/inference.rs docs/ep-01-verification-v0.2.md docs/formal-verification-v0.1.md docs/ep-01-independent-audit.md AGENTS.md | tar -x -C "$work/src"
    export TMPDIR="$work/tmp" EP01_FORMULAS="$work/formulas.rs" EP01_INFERENCE="$work/inherited.rs"
    cd "$work/src"
    {
      echo "Synthetic EP-01 v0.2 | tested revision $rev"
      date -u
      lean --version
      lake --version
      rustc --version
      rustfmt --version
      clippy-driver --version
      (cd formal; shasum -a 256 -c receipts/inputs.sha256; cd receipts; shasum -a 256 -c SHA256SUMS)
      echo '30088fdba7cd827a72428cc1bf15ac55f37cf2705e960d9ba8814b09b5a11e0a  research/src/contact/inference.rs' | shasum -a 256 -c -
      sed -n '23,28p' formal/controls.rs > "$EP01_FORMULAS"
      sed -n '18p;20,36p;63,74p;78,90p;96,106p' research/src/contact/inference.rs > "$EP01_INFERENCE"
      shasum -a 256 AGENTS.md docs/*.md formal/{*.lean,*.rs,lean-toolchain,lakefile.toml,lake-manifest.json,receipts/inputs.sha256,receipts/SHA256SUMS} formal/ep01-v02/*.rs research/src/contact/inference.rs > "$work/inputs.sha256"
      (cd "$work"; shasum -a 256 formulas.rs inherited.rs > excerpts.sha256)
      rustfmt --edition 2024 --check formal/verify.rs formal/ep01-v02/main.rs
      echo "rustfmt exit=0"
      for target in formal/verify.rs formal/ep01-v02/main.rs; do
        name=$(basename "$target" .rs)
        clippy-driver --edition=2024 -C overflow-checks=yes -D warnings --emit=metadata "$target" -o "$work/$name.rmeta"
        echo "Clippy $name exit=0"
        rustc --edition=2024 -C overflow-checks=yes -D warnings "$target" -o "$work/$name"
        echo "rustc $name exit=0"
      done
      "$work/verify" "$work/cases" > "$work/lean-and-pilot.log" 2>&1
      echo "Original pilot and Lean controls exit=0"
      "$work/main" > "$work/synthetic.log" 2>&1
      echo "Synthetic suite exit=0"
      rustc --edition=2024 -O -C overflow-checks=yes -D warnings formal/ep01-v02/main.rs -o "$work/optimized"
      "$work/optimized" > "$work/optimized.log" 2>&1
      cmp "$work/synthetic.log" "$work/optimized.log"
      echo "Optimized suite exit=0, byte-identical receipts"
    } | tee "$work/run.log"
    cd "$work"
    mkdir witness
    sed 's/\[d1 - d0, d2 - d0, d3 - d2, d1 - d3, d3 - d0\]/[d1 - d0, d1 - d3, d3 - d2, d2 - d0, d3 - d0]/' formulas.rs > witness/swapped.rs
    export EP01_FORMULAS="$work/witness/swapped.rs"
    rustc --edition=2024 -C overflow-checks=yes -D warnings src/formal/ep01-v02/main.rs -o witness/wrong
    export RUST_BACKTRACE=0
    rc=0
    ./witness/wrong > witness/rejection.log 2>&1 || rc=$?
    test "$rc" -eq 101
    grep -Fq 'required=[-1, -1, 0, 0, -1] observed=[-1, 0, 0, -1, -1]' witness/rejection.log
    grep -Fq 'failed: clean [1, 0, 0, 0]' witness/rejection.log
    echo "Synthetic G/L source exchange | rustc exit=0 | required exit=101 observed exit=$rc" > witness/status.txt
    shasum -a 256 witness/swapped.rs >> witness/status.txt
    shasum -a 256 -c "$receipts/excerpts.sha256"
    cmp inputs.sha256 "$receipts/inputs.sha256"
    cmp synthetic.log "$receipts/synthetic.log"
    cmp witness/status.txt "$receipts/status.txt"
    diff -u <(normalize_ep01_log src/formal/receipts/audit.txt) <(normalize_ep01_log lean-and-pilot.log)
  )
}
reproduce_ep01 verification
zmodload zsh/datetime
mkdir "$W/meter"
{
date -u
df -Pk "$W" | awk 'NR==2{print "available_external_KiB=" $4}'
du -sk "$HOME/.elan" | awk '{print "shared_elan_tree_KiB=" $1}'
echo "setup_download_bytes=0"
} > "$W/meter/resources.txt"
: > "$W/meter/samples.txt"
start=$EPOCHREALTIME
reproduce_ep01 replay &
pid=$!
while kill -0 "$pid" 2>/dev/null; do
  if [[ -d "$W/replay" ]]; then
    du -sk "$W/replay" | awk -v now="$EPOCHREALTIME" '{print now, $1}' >> "$W/meter/samples.txt"
  fi
  sleep 0.1
done
wait "$pid"
{
echo "replay_exit=0 wall_seconds=$(( EPOCHREALTIME - start ))"
awk 'm<$2{m=$2} END{print "samples=" NR, "sampled_peak_KiB=" m}' "$W/meter/samples.txt"
du -sk "$W/replay" | awk '{print "completed_KiB=" $1}'
for file in inputs.sha256 excerpts.sha256 synthetic.log optimized.log witness/status.txt; do
  cmp "$W/verification/$file" "$W/replay/$file"
  echo "$file matched first run"
done
} >> "$W/meter/resources.txt"
cat "$W/meter/resources.txt"
```
