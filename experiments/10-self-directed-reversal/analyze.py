#!/usr/bin/env python3
"""Verify the Stage 10 archive and render its preregistered analysis as Markdown."""

import csv
import gzip
import sys
from pathlib import Path

import numpy as np


ROOT = Path(__file__).resolve().parent
FIRST_ROOT = 20_000
BLOCKS = 32_768
CHECKPOINTS = (0, 64, 128, 256, 512, 1024, 2048, 4096)
PHASES = ("acquisition", "true-reversal", "sham")
ARMS = ("active", "replay", "action-blind", "frozen-new")
METRICS = (
    "pre_old", "reversal_new", "sham_old", "active_effect", "replay_effect",
    "blind_effect", "primary", "switch_effect",
)
BOUTS = 32
DRAWS = 10_000


def read_csv(path):
    with gzip.open(path, "rt", newline="") as file:
        yield from csv.DictReader(file)


def indices(row):
    index = int(row["root_seed"]) - FIRST_ROOT
    old = int(row["old_marker"])
    polarity = int(row["polarity"])
    phase = PHASES.index(row["phase"])
    checkpoint = CHECKPOINTS.index(int(row["bout"]))
    assert 0 <= index < BLOCKS and old in (0, 1) and polarity in (0, 1)
    assert int(row["new_marker"]) == old ^ 1
    assert (phase == 0) == (checkpoint == 0)
    return index, old, polarity, phase, checkpoint


def read_assays(path):
    shape = (BLOCKS, len(PHASES), len(CHECKPOINTS), len(ARMS))
    assay = np.zeros((*shape, 11), dtype=np.int16)
    seen = np.zeros(shape, dtype=bool)
    assignments = np.full((BLOCKS, 2), -1, dtype=np.int8)
    fields = ("new_choices", "new_old_left", "new_old_right",
              *(f"new_layout_{i}" for i in range(4)),
              "food", "stayed_with_food", "left_trap", "net_energy")
    for row in read_csv(path):
        index, old, polarity, phase, checkpoint = indices(row)
        arm = ARMS.index(row["arm"])
        slot = index, phase, checkpoint, arm
        assert not seen[slot]
        seen[slot] = True
        assay[slot] = [int(row[field]) for field in fields]
        if assignments[index, 0] == -1:
            assignments[index] = old, polarity
        else:
            assert tuple(assignments[index]) == (old, polarity)
    assert np.all(seen[:, 0, 0, :3]) and np.all(seen[:, 1:, 1:, :3])
    assert np.all(seen[:, 1:, -1, 3])
    assert seen.sum() == BLOCKS * (3 + 2 * (7 * 3 + 1))
    assert np.all(assay[..., 0] == assay[..., 1:3].sum(axis=-1))
    assert np.all(assay[..., 0] == assay[..., 3:7].sum(axis=-1))
    valid = assay[seen]
    assert np.all((valid[:, 7] >= 8) & (valid[:, 7] <= 24))
    assert np.all(valid[:, 8] <= valid[:, 7])
    assert np.all(valid[:, 9] <= BOUTS - valid[:, 7])
    earned = 12 * (valid[:, 8] - (BOUTS - valid[:, 7] - valid[:, 9])) - 2 * BOUTS
    assert np.array_equal(earned, valid[:, 10])
    assert np.all(np.bincount(2 * assignments[:, 0] + assignments[:, 1]) == BLOCKS // 4)
    return assay, assignments


def read_diagnostics(path, assignments):
    counts = np.zeros((BLOCKS, 3, 8, 16), dtype=np.uint16)
    first = np.zeros((BLOCKS, 3, 8), dtype=np.uint16)
    seen = np.zeros(first.shape, dtype=bool)
    fields = tuple(
        f"m{marker}_c{command}_p{pulse}_{bait}"
        for marker in range(2) for command in range(2) for pulse in range(2)
        for bait in ("trap", "food")
    )
    for row in read_csv(path):
        index, old, polarity, phase, checkpoint = indices(row)
        assert tuple(assignments[index]) == (old, polarity)
        slot = index, phase, checkpoint
        assert not seen[slot]
        seen[slot] = True
        first[slot] = int(row["first_new_probe"] or 0)
        counts[slot] = [int(row[field]) for field in fields]
    assert np.all(seen[:, 0, 0]) and np.all(seen[:, 1:, 1:])
    assert seen.sum() == BLOCKS * 15
    assert np.all(counts[:, 0, 0].sum(axis=-1) == 512)
    assert np.all(counts[:, 1:, 1:].sum(axis=-1) == np.diff(CHECKPOINTS))
    by_marker = counts.reshape(BLOCKS, 3, 8, 2, 8).sum(axis=-1)
    new = by_marker[np.arange(BLOCKS), :, :, assignments[:, 0] ^ 1]
    assert np.array_equal(first[:, 1:] > 0, new[:, 1:].cumsum(axis=-1) > 0)
    assert np.all(first[:, 1:] <= CHECKPOINTS)
    assert np.array_equal(np.maximum.accumulate(first[:, 1:], axis=-1), first[:, 1:])
    return counts, first


def verify_trace(path, assignments, counts, first):
    lookup = np.arange(BLOCKS)
    expected = sorted(np.concatenate([
        lookup[assignments[:, 0] == direction][:32] for direction in range(2)
    ]))
    worlds = {}
    seen = set()
    reconstructed = np.zeros((len(expected), 3, 8, 16), dtype=np.uint16)
    visits = np.zeros((len(expected), 3), dtype=np.uint16)
    sample_positions = {index: i for i, index in enumerate(expected)}
    rows = 0
    for row in read_csv(path):
        index = int(row["root_seed"]) - FIRST_ROOT
        position = sample_positions[index]
        old, polarity = map(int, assignments[index])
        phase = PHASES.index(row["phase"])
        bout = int(row["bout"])
        assert 1 <= bout <= (512 if phase == 0 else 4096)
        key = index, phase, bout
        assert key not in seen
        seen.add(key)
        marker = int(row["chosen_marker"])
        side = marker ^ int(row["marker_on_left"])
        command = int(row["active_command"])
        site = ("left", "right")[side]
        controlled = old ^ int(phase == 1)
        food, shadow, flip = (int(row[f"{site}_{field}"]) for field in ("food", "shadow", "flip"))
        pulse = food ^ (command if marker == controlled else shadow) ^ flip ^ polarity
        assert int(row["old_marker"]) == old and int(row["new_marker"]) == old ^ 1
        assert int(row["polarity"]) == polarity and int(row["controlled_marker"]) == controlled
        assert int(row["position"]) == (16, 24)[side]
        assert pulse == int(row["pulse"])
        assert int(row["payout"]) == (12 if food else -12)
        assert (row["probe_cost"], row["decision_tick"], row["feedback_tick"]) == ("2", "6", "8")
        assert int(row["net_energy"]) == int(row["stayed"]) * int(row["payout"]) - 2
        if phase:
            shared = tuple(row[k] for k in (
                "marker_on_left", "replay_command", "left_food", "left_shadow",
                "left_flip", "right_food", "right_shadow", "right_flip",
            ))
            if phase == 1:
                worlds[index, bout] = shared
            else:
                assert worlds.pop((index, bout)) == shared
        checkpoint = 0 if phase == 0 else int(np.searchsorted(CHECKPOINTS, bout))
        reconstructed[position, phase, checkpoint, marker * 8 + command * 4 + pulse * 2 + food] += 1
        if marker != old and visits[position, phase] == 0:
            visits[position, phase] = bout
        rows += 1
    assert not worlds
    assert rows == len(expected) * (512 + 2 * 4096)
    assert reconstructed.shape == counts[expected].shape
    assert np.array_equal(reconstructed, counts[expected])
    assert np.array_equal(visits[:, 0], first[expected, 0, 0])
    assert np.array_equal(visits[:, 1:], first[expected, 1:, -1])
    return rows


def summarize_blocks(assay, first):
    before = assay[:, 0, 0, :3, 0]
    final = assay[:, 1:, -1, :3, 0]
    arm_reversal = (final[:, 0] - final[:, 1]) * (100 / BOUTS)
    visited = first[:, 1:, -1] > 0
    # Passive learners have the donor's new-site exposure. They do not direct it.
    switched = (before[:, None] < BOUTS // 2) & (final > BOUTS // 2) & visited[..., None]
    switch_effect = (switched[:, 0, 0].astype(float) - switched[:, 1, 0]) * 100
    values = np.column_stack((
        (BOUTS - before[:, 0]) * (100 / BOUTS),
        final[:, 0, 0] * (100 / BOUTS),
        (BOUTS - final[:, 1, 0]) * (100 / BOUTS),
        arm_reversal,
        arm_reversal[:, 0] - arm_reversal[:, 1],
        switch_effect,
    ))
    return values, switched, visited


def inference(values, assignments):
    random = np.random.Generator(np.random.PCG64(102011))
    cells = [np.ascontiguousarray(values[(assignments[:, 0] == old) & (assignments[:, 1] == polarity)])
             for old in range(2) for polarity in range(2)]
    draws = np.empty((4, DRAWS, len(METRICS)))
    for target, cell in zip(draws, cells):
        for i in range(DRAWS):
            indices = random.integers(len(cell), size=len(cell), dtype=np.int32)
            weights = np.bincount(indices, minlength=len(cell))
            target[i] = weights @ cell / len(cell)
    by_direction = draws.reshape(2, 2, DRAWS, len(METRICS)).mean(axis=1)
    means = np.array([cell.mean(axis=0) for cell in cells]).reshape(2, 2, -1).mean(axis=1)
    distributions = (by_direction.mean(axis=0), *by_direction, by_direction[0] - by_direction[1])
    estimates = (means.mean(axis=0), *means, means[0] - means[1])
    return [
        dict(zip(METRICS, zip(mean, *np.percentile(draws, (2.5, 97.5), axis=0, method="linear"))))
        for mean, draws in zip(estimates, distributions)
    ]


def interval(row):
    estimate, lo, hi = row
    return f"{estimate:+.2f} [{lo:+.2f}, {hi:+.2f}]"


def above(row, threshold):
    return row[1] > threshold


def within(row):
    return row[1] >= -5 and row[2] <= 5


def report(assay, first, switched, visited, intervals, trace_rows):
    pooled, ab, ba, difference = intervals
    print("""# Stage 10 · Self-directed reversal results

[Approved protocol](DESIGN.md) · [Frozen assay summaries](assays.csv.gz) · [Online probe counts](diagnostics.csv.gz) · [Online audit traces](trace.csv.gz) · [Analysis script](analyze.py)

The analysis keeps all 32,768 approved seed blocks and pairs true reversal with sham from each block's single learned history. The unit of inference is the seed block. Brackets give pointwise 95% intervals from 10,000 whole-block bootstrap draws stratified by marker and polarity.

## Final effects

Values are percentage points. A reversal effect is final new-marker share in true reversal minus sham. Both branches have the same pre-switch assay within each block.

| Contrast | Pooled | A→B | B→A |
| --- | ---: | ---: | ---: |""")
    for label, metric in (
        ("Active reversal effect", "active_effect"),
        ("Exact replay reversal effect", "replay_effect"),
        ("Action-blind reversal effect", "blind_effect"),
        ("Active minus exact replay", "primary"),
        ("Within-learner switch excess", "switch_effect"),
    ):
        print(f"| {label} | {' | '.join(interval(i[metric]) for i in (pooled, ab, ba))} |")
    print(f"\nThe A→B minus B→A primary contrast was **{interval(difference['primary'])} pp**.")
    print("\n## Approved checks\n\n| Criterion | Result |\n| --- | --- |")
    checks = [
        ("Active pre-switch old-site preference above 50%", above(pooled["pre_old"], 50)),
        ("Active final true-reversal new-site preference above 50%", above(pooled["reversal_new"], 50)),
        ("Active final sham old-site preference above 50%", above(pooled["sham_old"], 50)),
        ("Active reversal effect above zero", above(pooled["active_effect"], 0)),
        ("Within-learner switch excess above zero", above(pooled["switch_effect"], 0)),
        ("Pooled active-minus-replay advantage above +5 pp", above(pooled["primary"], 5)),
        ("Replay effect within ±5 pp pooled and in both directions", all(within(x["replay_effect"]) for x in (pooled, ab, ba))),
        ("Action-blind effect within ±5 pp pooled and in both directions", all(within(x["blind_effect"]) for x in (pooled, ab, ba))),
        ("Active-minus-replay contrast above zero in both directions", all(above(x["primary"], 0) for x in (ab, ba))),
        ("Difference between directions within ±5 pp", within(difference["primary"])),
    ]
    for label, passed in checks:
        print(f"| {label} | {'Met' if passed else 'Unmet'} |")
    print("\n| Active preference used in the decision rule | Percent with 95% interval |\n| --- | ---: |")
    for label, metric in (
        ("Pre-switch old marker", "pre_old"),
        ("Final new marker in true reversal", "reversal_new"),
        ("Final old marker in sham", "sham_old"),
    ):
        est, lo, hi = pooled[metric]
        print(f"| {label} | {est:.2f} [{lo:.2f}, {hi:.2f}] |")
    print("\n## First-probe trajectory\n")
    print("Values are percentages of frozen bouts with a first probe at the new marker. The two columns for each arm show true reversal and sham, respectively.\n")
    print("| Bouts after boundary | Active reversal | Active sham | Replay reversal | Replay sham | Action-blind reversal | Action-blind sham |")
    print("| ---: | ---: | ---: | ---: | ---: | ---: | ---: |")
    for i, bout in enumerate(CHECKPOINTS):
        data = assay[:, 0, 0, :3, 0].mean(axis=0).repeat(2) if i == 0 else assay[:, 1:, i, :3, 0].mean(axis=0).T.ravel()
        print(f"| {bout:,} | {' | '.join(f'{x * 100 / BOUTS:.2f}' for x in data)} |")
    print("\n## Visits and within-learner switches\n")
    print("A counted switch requires pre-switch preference for old, a post-boundary visit at the new site, and final preference for new. A passive reproduction is a switch pattern in either matched passive learner on a block that switched in the active arm. This overlap is descriptive. The passive equivalence checks use reversal effects over all blocks.\n")
    print("| Branch | Never visited new | Visited without switching | Switched, passive pattern absent | Switched, passive pattern present | Median first visit among visitors |")
    print("| --- | ---: | ---: | ---: | ---: | ---: |")
    for branch, label in enumerate(("True reversal", "Sham")):
        present = visited[:, branch]
        active = switched[:, branch, 0]
        passive = switched[:, branch, 1:].any(axis=1)
        values = [~present, present & ~active, active & ~passive, active & passive]
        visit_bouts = first[present, branch + 1, -1]
        print(f"| {label} | {' | '.join(f'{x.sum():,}' for x in values)} | {np.median(visit_bouts):.0f} |")
    print("\nNo-visit trajectories are censored at 4,096 bouts. They stay in the switch and preference denominators.\n")
    active_reversal = switched[:, 0, 0]
    matching_replay, matching_blind = switched[active_reversal, 0, 1:].sum(axis=0)
    print(f"Of {active_reversal.sum():,} active switches in true reversal, {matching_replay:,} had a matching "
          f"switch in exact replay and {matching_blind:,} had one in the action-blind arm. The two overlaps can include the same block.\n")
    print("| Final active preference diagnostic | True reversal (%) | Sham (%) |")
    print("| --- | ---: | ---: |")
    for name, arm in (("Final snapshot", 0), ("New-site counts held at pre-switch values", 3)):
        r, s = assay[:, 1:, -1, arm, 0].mean(axis=0) * (100 / BOUTS)
        print(f"| {name} | {r:.2f} | {s:.2f} |")
    print("\nThe frozen diagnostic retains the realized old-site history. It does not model how the learner would have sampled online with its new-site updates removed.")
    print("\n## Position and secondary decision measures\n")
    print("| Final first probe at new marker | Active reversal (%) | Active sham (%) |")
    print("| --- | ---: | ---: |")
    for name, column, n in (
        ("Old marker on left", 1, 16), ("Old marker on right", 2, 16),
        ("Cells 4–12", 3, 8), ("Cells 11–19", 4, 8),
        ("Cells 20–28", 5, 8), ("Cells 29–37", 6, 8),
    ):
        r, s = assay[:, 1:, -1, 0, column].mean(axis=0) * (100 / n)
        print(f"| {name} | {r:.2f} | {s:.2f} |")
    print("\n| Final branch and arm | Balanced accuracy (%) | Stay with food (%) | Leave trap (%) | Net energy per bout |")
    print("| --- | ---: | ---: | ---: | ---: |")
    for phase in (1, 2):
        for arm in range(3):
            rows = assay[:, phase, -1, arm]
            stay = rows[:, 8] / rows[:, 7]
            leave = rows[:, 9] / (BOUTS - rows[:, 7])
            print(f"| {PHASES[phase]} · {ARMS[arm]} | {50 * (stay + leave).mean():.2f} | "
                  f"{100 * stay.mean():.2f} | {100 * leave.mean():.2f} | {rows[:, 10].mean() / BOUTS:.2f} |")
    print("""
Stay-or-leave accuracy remains secondary. M4 remains a [historical reference](../07-active-probing/README.md).

## Interpretation
""")
    start = assay[:, 0, 0, 0, 0].mean() * (100 / BOUTS)
    reversal = pooled["reversal_new"][0]
    sham = 100 - pooled["sham_old"][0]
    print(f"The full approved criteria were {'met' if all(passed for _, passed in checks) else 'unmet'}. "
          f"Active learners chose the new site in {start:.2f}% of frozen bouts before the boundary, "
          f"{reversal:.2f}% at the end of true reversal, and {sham:.2f}% at the end of sham. "
          f"The active contrast combines a {reversal - start:+.2f}-point change in true reversal with a "
          f"{sham - start:+.2f}-point change in sham.")
    print(f"\n{100 * (~visited[:, 0]).mean():.2f}% of active learners never sampled the new site after true reversal. "
          f"This limits the information they could gather about the new contingency. "
          f"The exact replay assay measures preference after yoked exposure. The donor still decides which places its passive partner samples.")
    print("""
## Archive verification
""")
    print(f"The analysis checked all {BLOCKS:,} assignments, all {BLOCKS * 47:,} frozen assay summaries, "
          f"all {BLOCKS * 15:,} online checkpoint records, and {trace_rows:,} shared online audit events.")
    print("""
- `assays.csv.gz` holds one row per root, checkpoint, branch, and arm. The pre-switch result is stored once and shared. Counts refer to 32 scenes. Net energy is a sum across those scenes. The `frozen-new` rows are final diagnostic snapshots.
- `diagnostics.csv.gz` holds one row per root, branch, and checkpoint. Fields such as `m0_c1_p0_food` count the specified marker, donor command, pulse, and terminal bait type within the preceding interval. `first_new_probe` is cumulative in each phase and blank before the first visit.
- `trace.csv.gz` holds one record per realized donor probe for the 32 lowest roots in each direction. Site, pulse, and terminal outcome were shared with both passive learners. The replay command is a separate field. Both physical sites' latent draws are audit fields only.
""".rstrip())


def main():
    directory = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT
    assay, assignments = read_assays(directory / "assays.csv.gz")
    counts, first = read_diagnostics(directory / "diagnostics.csv.gz", assignments)
    trace_rows = verify_trace(directory / "trace.csv.gz", assignments, counts, first)
    values, switched, visited = summarize_blocks(assay, first)
    intervals = inference(values, assignments)
    report(assay, first, switched, visited, intervals, trace_rows)


if __name__ == "__main__":
    main()
