"""Stage 13 (adapted from Stage 12) verification and paired analysis. Run with Python 3 and NumPy."""

import csv
import gzip
from pathlib import Path
import sys
import numpy as np

BASE = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent
N = 32768
TIMES = [0, 64, 128, 256, 512, 1024, 2048, 4096]
ARMS = ["Active", "Shuffled", "Replay", "Blind", "Labelled copy"]
PHASES = ["acquisition", "true-reversal", "sham"]
READS = [0, 2, 4, 6, 7]


def load(policy):
    # Row order within root is shared acquisition, reversal, sham.
    data = np.loadtxt(
        BASE / f"{policy}-scores.csv.gz", delimiter=",", skiprows=1, dtype=np.int32
    )
    assert data.shape == (N * 30, 135)
    data = data.reshape(N, 15, 2, 135)
    old = data[:, 0, 0, 1]
    polarity = data[:, 0, 0, 2]
    cells = 2 * old + polarity
    assert np.array_equal(np.bincount(cells), [8192] * 4)
    assert np.all(data[..., 0] == np.arange(140000, 172768)[:, None, None])
    assert np.all(data[..., 1:3] == data[:, 0:1, 0:1, 1:3])
    assert np.all(data[..., 3] == np.array([0] + [1] * 7 + [2] * 7)[None, :, None])
    assert np.all(data[..., 4] == np.array(TIMES + TIMES[1:])[None, :, None])
    assert np.all(data[:, :, 0, 5] == old[:, None]) and np.all(
        data[:, :, 1, 5] == 1 - old[:, None]
    )
    tables = data[..., 7:72].reshape(N, 15, 2, 5, 13)
    counts = tables[..., :8].reshape(N, 15, 2, 5, 2, 2, 2)
    free = tables[..., 8:]
    scores = data[..., 72:].reshape(N, 15, 2, 9, 7)
    assert np.array_equal(tables[..., 0, :], tables[..., 4, :])
    assert np.array_equal(scores[..., :2, :], scores[..., 7:, :])
    assert np.array_equal(free[:, :, 0], free[:, :, 1])
    assert np.all((scores[..., :4] >= 0) & (scores[..., :4] <= 16))
    assert np.all((scores[..., 4:] >= 0) & (scores[..., 4:] <= 32))
    for k in range(15):
        visits = counts[:, k].sum(axis=(-1, -2))
        assert np.array_equal(visits[:, :, 0], visits[:, :, 1])
        assert np.all(visits.sum(axis=(1, 3)) == 512 + data[0, k, 0, 4])
        assert np.all(data[:, k, :, 6] <= 2 * visits[:, :, 0].min(axis=-1))
        assert np.all(scores[:, k, int(1 <= k <= 7), 6, :4].sum(axis=-1) == 32)
        # At a controlled site the same pulse maps to opposite outcomes
        # across commands. Inversion complements correctness in aggregate.
        controlled = scores[:, k, int(1 <= k <= 7), :, :4].sum(axis=-1)
        assert np.all(accuracy_pair_sum(controlled) == 64)
        for arm in range(1, 5):
            assert np.array_equal(
                counts[:, k, :, 0].sum(axis=2), counts[:, k, :, arm].sum(axis=2)
            )
    return data, cells, counts, free, scores


def accuracy_pair_sum(correct):
    return correct[:, [0, 2, 4, 7]] + correct[:, [1, 3, 5, 8]]


def verify_sample(policy, cells, counts, scores, ledger):
    import hashlib

    digest = hashlib.sha256()
    sample = set(np.concatenate([np.flatnonzero(cells // 2 == d)[:32] for d in (0, 1)]))
    observed = set()
    with gzip.open(BASE / f"{policy}-online.csv.gz", "rt") as stream:
        for n, row in enumerate(csv.DictReader(stream), 1):
            i = int(row["root_seed"]) - 140000
            phase = PHASES.index(row["phase"])
            bout = int(row["bout"])
            if bout == 1:
                if phase == 0:
                    world = {}
                    history = np.zeros((2, 3, 2, 2, 2), dtype=int)
                else:
                    history = initial.copy()
                redirects = []
            if phase:
                index = (bout - 1) // 64
                if row["trigger"] == "Random":
                    assert index == len(redirects)
                    redirects.append(bout)
                signature = tuple(
                    row[k]
                    for k in (
                        "marker_on_left",
                        "replay_command",
                        "left_food",
                        "left_shadow",
                        "left_flip",
                        "right_food",
                        "right_shadow",
                        "right_flip",
                        "trigger",
                    )
                )
                assert world.setdefault(bout, signature) == signature
                digest.update("".join(signature).encode())
            m = int(row["chosen_marker"])
            c = int(row["active_command"])
            p = int(row["pulse"])
            food = int(row["payout"]) > 0
            if row["trigger"] == "Random":
                a, b = history[m, 0].sum(axis=(1, 2))
                expected = (
                    f"{bout}.{row['proposal']}{row['proposal_command']}.{m}{c}.{a}.{b}"
                )
                assert ledger[policy, i, phase][index] == expected
            else:
                assert (m, c) == (int(row["proposal"]), int(row["proposal_command"]))
            assert (row["probe_cost"], row["decision_tick"], row["feedback_tick"]) == (
                "2",
                "6",
                "8",
            )
            harm, good = history[m, 0, c, p]
            assert float(row["prediction"]) == (good + 1) / (good + harm + 2)
            assert int(row["stayed"]) == int(good > harm)
            for a, label in enumerate((c, int(row["replay_command"]), 0)):
                history[m, a, label, p, int(food)] += 1
            if not phase and bout == 512:
                initial = history.copy()
                k = 0
            elif phase and bout in TIMES:
                k = TIMES.index(bout) + 7 * (phase - 1)
                assert len(redirects) == bout // 64
            else:
                continue
            assert i in sample and (i, k) not in observed
            observed.add((i, k))
            for site in (0, 1):
                actual = counts[i, k, site]
                assert np.array_equal(
                    history[site ^ (cells[i] // 2)], actual[[0, 2, 3]]
                )
    assert n == 64 * 8704 and len(observed) == 64 * 15
    seen = set()
    decisions = np.zeros((64, 15, 2, 9, 4), dtype=int)
    sample_index = {root: j for j, root in enumerate(sorted(sample))}
    with gzip.open(BASE / f"{policy}-matched.csv.gz", "rt") as stream:
        reader = csv.reader(stream)
        next(reader)
        for n, row in enumerate(reader, 1):
            digest.update(",".join(row[:13]).encode())
            i = int(row[0]) - 140000
            old, pol = map(int, row[1:3])
            phase = PHASES.index(row[3])
            t, m, scene, pos, food, c, pulse, flip, shadow = map(int, row[4:13])
            k = TIMES.index(t) + (7 if phase == 2 else 0)
            site = old ^ m
            assert (i, k) in observed and cells[i] == 2 * old + pol
            key = i, k, site, scene, c
            assert key not in seen
            seen.add(key)
            side = site ^ ((scene >> 2) & 1)
            assert pos == (4, 11, 20, 29)[scene % 4] + 8 * side
            assert food == (scene >> (3 + side)) & 1
            action = c if site == int(phase == 1) else shadow
            assert pulse == food ^ action ^ flip ^ pol
            tables = counts[i, k, site]
            for j, a in enumerate((0, 0, 1, 1, 2, 2, 3, 4, 4)):
                label = 0 if j == 6 else c ^ int(j in (1, 3, 5, 8))
                harm, good = tables[a, label, pulse]
                assert int(row[13 + j]) == int(good > harm)
                decisions[sample_index[i], k, site, j, c + 2 * (1 - food)] += int(
                    (good > harm) == bool(food)
                )
    assert n == 64 * 15 * 128
    assert np.array_equal(decisions, scores[sorted(sample), :, :, :, :4])

    return digest.digest()


def bootstrap(metrics, cells):
    matrix = np.column_stack(list(metrics.values()))
    rng = np.random.Generator(np.random.PCG64(132014))
    draws = np.zeros((2, 10000, len(metrics)))
    means = []
    for cell in range(4):
        group = matrix[cells == cell]
        means.append(group.mean(axis=0))
        for start in range(0, 10000, 100):
            indices = rng.integers(8192, size=(100, 8192), dtype=np.int32)
            weights = np.array(
                [np.bincount(x, minlength=8192) for x in indices], dtype=float
            )
            draws[cell // 2, start : start + 100] += weights @ group / 16384
    ab, ba = np.array(means).reshape(2, 2, -1).mean(axis=1)
    results = []
    for estimate, dist in zip(
        ((ab + ba) / 2, ab, ba, ab - ba),
        (draws.mean(axis=0), *draws, draws[0] - draws[1]),
    ):
        results.append(
            dict(
                zip(
                    metrics,
                    zip(
                        estimate,
                        *np.percentile(dist, [2.5, 97.5], axis=0, method="linear"),
                    ),
                )
            )
        )
    return results, means


def table(header, rows, *, last=False):
    print("| " + " | ".join(header.split()) + " |")
    print("|" + "---|" * len(header.split()))
    for row in rows:
        assert len(row) == len(header.split())
        print(
            "| "
            + " | ".join(f"{x:.2f}" if isinstance(x, float) else str(x) for x in row)
            + " |"
        )
    if not last:
        print()


def verify_ledger():
    ledger = {}
    # Keep just the sampled histories for reconstruction from individual bouts.
    sampled = set()
    selected = [0, 0]
    with gzip.open(BASE / "R-scores.csv.gz", "rt") as scores:
        next(scores)
        for line in scores:
            root, old, _ = line.split(",", 2)
            i = int(root) - 140000
            if i not in sampled and selected[int(old)] < 32:
                sampled.add(i)
                selected[int(old)] += 1
            if len(sampled) == 64:
                break
    # Each six-row group shares the offset and fair draw in each window.
    result = np.zeros((3, 2, 11), dtype=np.int64)
    with gzip.open(BASE / "slots.csv.gz", "rt") as f:
        next(f)
        for i, line in enumerate(f):
            policy, root, branch, *fields, slots = line.split(",")
            p = i % 6 // 2
            assert (
                policy == "RSC"[p]
                and int(root) == 140000 + i // 6
                and int(branch) == 1 + i % 2
            )
            values = list(map(int, fields))
            result[p, i % 2] += values
            if i % 6 == 0:
                draws = []
                markers = []
            changes = [0] * 4
            sites = [0] * 2
            ties = 0
            records = slots.split()
            assert len(records) == 64
            if i // 6 in sampled:
                ledger[policy, i // 6, 1 + i % 2] = records
            for j, slot in enumerate(records):
                t, proposal, action, a, b = slot.split(".")
                m, c = map(int, action)
                assert (int(t) - 1) // 64 == j
                if i % 6 == 0:
                    draws.append((t, c))
                at, fair = draws[j]
                assert t == at
                if p == 0:
                    assert action[0] != proposal[0]
                else:
                    if i % 6 == 2:
                        if j % 2:
                            assert markers[-1] != m
                        markers.append(m)
                    assert markers[j] == m
                assert c == (int(int(a) > int(b)) if p == 2 and a != b else fair)
                ties += int(a == b)
                sites[m] += 1
                changes[
                    (proposal[0] != action[0]) + 2 * (proposal[1] != action[1])
                ] += 1
            assert values[:7] == changes + sites + [ties]
            if p:
                assert sites == [32, 32]
            food, stay, leave, energy = values[7:]
            assert energy == 12 * (stay + leave + food - 4096) - 8192
        assert i + 1 == N * 6
    return result, ledger


def collect(ledger):
    metrics = {}
    exposure = []
    decisions = []
    trajectory = []
    switching = []
    for policy in "RSC":
        data, cells, counts, free, scores = load(policy)
        draws = verify_sample(policy, cells, counts, scores, ledger)
        if policy == "R":
            reference_draws = draws
            initial = data[:, 0].copy()
            reference = {}
        assert reference_draws == draws
        assert np.array_equal(initial, data[:, 0])
        for branch, k, controlled in [("true", 7, 1), ("sham", 14, 0)]:
            for m, site in enumerate(["old", "new"]):
                pairs = counts[:, k, m, 0].sum(axis=-1)
                pre = counts[:, 0, m, 0].sum(axis=-1)
                for period, x, changed in [
                    ("initial", pre, data[:, 0, m, 6]),
                    ("continued", pairs - pre, data[:, k, m, 6] - data[:, 0, m, 6]),
                    ("total", pairs, data[:, k, m, 6]),
                ]:
                    if period == "initial" and (branch != "true" or policy != "R"):
                        continue
                    freq = x.sum(axis=-1)
                    visits = freq.sum(axis=1)
                    cov = freq.min(axis=1)
                    assert np.all(x >= 0) and np.all(
                        (changed >= 0) & (changed <= 2 * cov)
                    )
                    exposure.append(
                        [
                            policy if period != "initial" else "all",
                            branch if period != "initial" else "shared",
                            site,
                            period,
                            *freq.mean(axis=0),
                            cov.mean(),
                            *np.percentile(cov, [5, 50, 95]),
                            (100 * cov / np.maximum(visits, 1)).mean(),
                            (freq[:, 0] == freq[:, 1]).sum(),
                            (visits == 0).sum(),
                            ((freq == 0).sum(axis=1) == 1).sum(),
                            (x == 0).any(axis=(1, 2)).sum(),
                            (changed == 0).sum(),
                            100 * changed.sum() / visits.sum(),
                        ]
                    )
                for name, r in zip(ARMS, READS):
                    row = scores[:, k, m, r]
                    stay = row[:, :2].sum(axis=1)
                    leave = row[:, 2:4].sum(axis=1)
                    inv = (
                        "—"
                        if r == 6
                        else scores[:, k, m, r + 1, :4].sum(axis=1).mean() * 100 / 64
                    )
                    decisions.append(
                        [
                            policy,
                            branch,
                            site,
                            name,
                            (stay + leave).mean() * 100 / 64,
                            inv,
                            stay.mean() * 3.125,
                            leave.mean() * 3.125,
                            12 * (stay + leave - 32).mean() / 64 - 2,
                            row[:, 5].mean() * 3.125 if m == controlled else "—",
                            row[:, 6].mean() * 3.125,
                        ]
                    )
            visits = counts[:, k, 1, 0].sum(axis=(1, 2, 3)) > counts[:, 0, 1, 0].sum(
                axis=(1, 2, 3)
            )
            switches = []
            for arm, name in enumerate(ARMS):
                new, food, stay, leave, energy = free[:, k, 0, arm].T
                switch = 100.0 * ((free[:, 0, 0, arm, 0] < 16) & visits & (new > 16))
                switches.append(switch)
                switching.append(
                    [
                        policy,
                        branch,
                        name,
                        switch.mean(),
                        new.mean() * 3.125,
                        50 * (stay / food + leave / (32 - food)).mean(),
                        energy.mean() / 32,
                    ]
                )
            m = controlled
            freq = counts[:, k, m, 0].sum(axis=(-1, -2))
            own = 1 - freq.argmax(axis=1)
            if policy == "R":
                reference[branch] = own.copy()
            ref = reference[branch]
            early = 1 - counts[:, 0, m, 0].sum(axis=(-1, -2)).argmax(axis=1)
            idx = np.arange(N)
            for t in TIMES:
                j = TIMES.index(t) + (7 if t and branch == "sham" else 0)
                row = scores[:, j, m, 0]
                cmd = (row[:, :2] + row[:, 2:4]) * 3.125
                trajectory.append(
                    [
                        policy,
                        branch,
                        t,
                        cmd[idx, ref].mean(),
                        cmd[idx, 1 - ref].mean(),
                        cmd.mean(),
                        scores[:, j, m, 2, :4].sum(axis=1).mean() * 100 / 64,
                    ]
                )
            active = cmd.mean(axis=1)
            shuffled = scores[:, k, m, 2, :4].sum(axis=1) * 100 / 64
            shadow = scores[:, k, 1 - m, :, :4].sum(axis=-1) * 100 / 64
            choice = free[:, k, 0, 0, 0] * 3.125
            values = dict(
                minority=cmd[idx, ref],
                majority=cmd[idx, 1 - ref],
                own=cmd[idx, own],
                own_majority=cmd[idx, 1 - own],
                gap=cmd[idx, 1 - own] - cmd[idx, own],
                changed_rank=100.0 * (ref != own),
                initial_rank=cmd[idx, early],
                cmd0=cmd[:, 0],
                cmd1=cmd[:, 1],
                active=active,
                shuffled=shuffled,
                H=active - shuffled,
                shadow_H=shadow[:, 0] - shadow[:, 2],
                coverage=freq.min(axis=1).astype(float),
                choice=choice if m else 100 - choice,
                switch=switches[0],
            )
            for key, value in values.items():
                metrics[f"{branch} {key} {policy}"] = value
        metrics[f"retained {policy}"] = (
            metrics[f"true switch {policy}"] - metrics[f"sham switch {policy}"]
        )
        del data, counts, free, scores
    for key in list(metrics):
        if key.endswith(" R"):
            for a, b in ("CS", "CR", "SR"):
                metrics[key[:-1] + a + "-" + b] = (
                    metrics[key[:-1] + a] - metrics[key[:-1] + b]
                )
    return metrics, cells, exposure, decisions, trajectory, switching


def report():
    if not __debug__:
        raise RuntimeError("Verification requires assertions enabled")
    budget, ledger = verify_ledger()
    metrics, cells, exposure, decisions, trajectory, switching = collect(ledger)
    intervals, _ = bootstrap(metrics, cells)
    pooled, ab, ba, diff = intervals

    def show(x):
        return f"{x[0]:.2f} [{x[1]:.2f}, {x[2]:.2f}]"

    print("# Stage 13 · Command coverage at fixed cost\n")
    print(
        "[Approved protocol](DESIGN.md) · [Interpretation and verification](NOTES.md) · [Analysis](analyze.py)\n"
    )
    print(
        "32,768 roots, each with a shared 512-bout acquisition and six continuations. R redirects to the opposite marker. S and C split 64 scheduled probes equally between physical markers. R and S draw commands fairly. C favors the less used command at each scheduled marker. All other choices follow the same greedy rule.\n"
    )
    print("## Primary and sham estimates\n")
    print(
        "The reference minority is the less used physical command in R at the end of the corresponding branch. H is active balanced accuracy minus shuffled accuracy, averaged equally over commands. True reversal tests the new marker. Sham tests the old marker. All intervals use the same 10,000 stratified whole-root bootstrap draws.\n"
    )
    table(
        "Endpoint R S C C−S C−R S−R",
        (
            [
                key,
                *[
                    show(pooled[key + " " + p])
                    for p in ["R", "S", "C", "C-S", "C-R", "S-R"]
                ],
            ]
            for key in [
                "true minority",
                "true majority",
                "true coverage",
                "true H",
                "sham minority",
                "sham majority",
                "sham active",
                "sham shuffled",
                "sham H",
                "retained",
            ]
        ),
    )
    print("## Prespecified checks\n")
    checks = []

    def check(key, limit, group=pooled, label="", band=False):
        _, lo, hi = group[key]
        if band:
            result = (
                "Inside"
                if lo > -limit and hi < limit
                else ("Outside" if hi <= -limit or lo >= limit else "Inconclusive")
            )
        else:
            result = (
                "Pass" if lo > limit else ("Miss" if hi <= limit else "Inconclusive")
            )
        checks.append(
            [
                key + " " + label,
                ("within ±" if band else "above ") + str(limit),
                show(group[key]),
                result,
            ]
        )

    check("true minority C-S", 5)
    check("true minority C-R", 5)
    check("true coverage C-S", 0)
    check("true own C-S", 0)
    check("true own C-R", 0)
    check("sham H R", 5)
    for p in ["C", "S"]:
        for key, limit in [
            ("true minority", 5),
            ("true coverage", 0),
            ("true own", 0),
            ("sham H", 0),
            ("sham active", 0),
            ("sham minority", 5),
            ("true majority", -5),
            ("sham majority", -5),
            ("true choice", -5),
            ("sham choice", -5),
            ("retained", -5),
        ]:
            if p == "C" and key in ["true minority", "true own"]:
                continue
            check(f"{key} {p}-R", limit)
        for key, limit in [
            ("true H", 5),
            ("sham H", 5),
            ("sham cmd0", 50),
            ("sham cmd1", 50),
        ]:
            check(f"{key} {p}", limit)
    check("sham H C-S", 0)
    check("sham minority C-S", 5)
    for p in "RSC":
        for b in ["true", "sham"]:
            check(f"{b} shadow_H {p}", 5, band=True)
    for key in [
        "true minority C-S",
        "true minority S-R",
        "true minority C-R",
        "sham minority C-R",
        "sham minority S-R",
        "sham minority C-S",
    ]:
        check(key, 0, ab, "A→B")
        check(key, 0, ba, "B→A")
        check(key, 5, diff, "direction gap", True)
    check("true minority C-S", 5, band=True)
    check("sham minority C-S", 5, band=True)
    table("Metric Rule Estimate Outcome", checks)
    print(
        "A miss on the R sham H threshold replicates the shortfall. Equivalence concerns the directional difference or the specified margin. It does not imply improvement. All checks use full precision.\n"
    )
    print("## Scheduled interventions and online outcomes\n")
    print(
        "Counts are totals across roots. Changes compare the proposed pair with the executed pair. Ties count equal pre-probe frequencies at the executed marker. Energy is mean net energy over 4,096 bouts per root. Online stay and leave rates pool each outcome type.\n"
    )
    rows = []
    for i, p in enumerate("RSC"):
        for j, b in enumerate(["true", "sham"]):
            *counts, food, stay, leave, energy = budget[i, j]
            rows.append(
                [
                    p,
                    b,
                    *counts,
                    energy / N,
                    100 * stay / food,
                    100 * leave / (4096 * N - food),
                ]
            )
    table(
        "Policy Branch Neither Marker-only Command-only Both A B Ties Energy Stay-food% Leave-trap%",
        rows,
    )
    print("## Coverage by phase\n")
    print(
        "Command visits and minimum visits are means. The distribution columns describe the minimum. Share is the mean minority percentage with zero for empty sites. Tied through unchanged are root counts. Changed is the percentage of all observations whose labels changed.\n"
    )
    table(
        "Policy Branch Site Period Cmd0 Cmd1 Minimum P5 P50 P95 Share Tied Unvisited One-missing Missing-cell Unchanged Changed%",
        exposure,
    )
    print("## Matched decisions by history\n")
    print(
        "Rates are percentages. Energy is per probe. The last columns require both paired decisions correct. Same-pulse pairs apply only at controlled sites. Blind and inverted scores at controlled sites are calibration checks.\n"
    )
    table(
        "Policy Branch Site History Accuracy Inverted Stay-food Leave-trap Energy Same-pulse Fixed-command",
        decisions,
    )
    print("## Free decisions\n")
    print(
        "Switch requires strict old preference initially, an online visit to new and strict new preference finally. New is always the physical complement of old. Energy is per probe.\n"
    )
    table("Policy Branch History Switch% New% Balanced% Energy", switching)
    print("## Frozen matched accuracy over time\n")
    print(
        "Final R ranks are held fixed. Time zero uses the original mapping even for the future reversal site.\n"
    )
    table("Policy Branch Bouts Minority Majority Active Shuffled", trajectory)
    print("## All estimates and paired 95% intervals\n")
    print(
        "Rates use percentages and contrasts use percentage points, except coverage in visits. Minority and majority follow R. Own and own_majority follow each policy’s final ranking. Gap is own majority minus own minority. Changed_rank measures disagreement with R. Initial_rank uses the acquisition minority. Choice measures controlled-site selection. Retained is true minus sham switching. Shadow_H scores the uncontrolled site. Each direction includes 16,384 roots split equally by polarity.\n"
    )
    table(
        "Metric Pooled A→B B→A A→B-minus-B→A",
        ([key, *[show(g[key]) for g in intervals]] for key in sorted(metrics)),
        last=True,
    )


if __name__ == "__main__":
    report()
