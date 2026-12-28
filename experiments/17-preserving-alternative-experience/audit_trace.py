"""Independently replay the lowest root per direction and panel, including interventions."""

import csv, gzip, sys
from collections import deque
from itertools import groupby
from pathlib import Path
from concurrent.futures import ProcessPoolExecutor

base = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent / "data"


def value(e, i):
    a, b, c, d = e[i : i + 4]
    n = a + b + c + d + 2
    return (
        (a + b + 1) / n * max(0, 12 * (b - a) / (a + b + 2))
        + (c + d + 1) / n * max(0, 12 * (d - c) / (c + d + 2))
        - 2
    )


def check(start):
    def rows(name):
        with gzip.open(base / f"{name}-{start:03}.csv.gz", "rt") as f:
            yield from csv.DictReader(f)

    def panel(r):
        return (r - 540000) // 256

    samples = {}
    for x in rows("lives"):
        r = int(x["root"])
        key = panel(r), x["old"]
        samples[key] = min(r, samples.get(key, r))
    sample = set(samples.values())
    assert len(sample) == 16
    life = {
        (int(x["root"]), int(x["context"]), x["arm"]): x
        for x in rows("lives")
        if int(x["root"]) in sample
    }
    plans = {k: set() for k in life}
    for x in rows("slots"):
        r = int(x["root"])
        if r not in sample:
            continue
        t = 0
        for dt in x["times"].split(".")[:-1]:
            t += int(dt, 16)
            plans[r, int(x["context"]), x["arm"]].add(t)
    q = {
        (int(x["controller"]), x["arm"], int(x["state"])): int(
            float(x["q1"]) > float(x["q0"]) and int(x["state"]) % 3 != 0
        )
        for x in rows("tables")
        if x["epoch"] == "256"
    }
    forks = {
        (int(x["root"]), int(x["setting"])): x
        for x in rows("forks")
        if int(x["root"]) in sample
    }
    copies = {
        (int(x["root"]), int(x["setting"]), x["copy"]): x
        for x in rows("copies")
        if int(x["root"]) in sample
    }
    expected = (
        set(life)
        | {(r, 8, "A") for r in sample}
        | {(r, s + j, a) for r, s, a in copies for j in [0, 4]}
    )
    checked = set()
    total = 0
    worlds, acquired, snapshots = {}, {}, {}
    with gzip.open(base / f"trace-{start:03}.csv.gz", "rt") as source:
        lines = csv.reader(source)
        next(lines)
        for key, group in groupby(lines, lambda z: (int(z[0]), int(z[1]), z[2])):
            r, k, arm = key
            assert key in expected and key not in checked
            checked.add(key)
            info = life[r, 0, "A"]
            b, old, pol = map(int, [info["boundary"], info["old"], info["polarity"]])
            diag = key not in life and k != 8
            tag = arm if not diag else (arm[1] if len(arm) == 2 else "H")
            first = 1
            energy = 64 + 128 * ((k // 2) % 2)
            tokens = 64
            running = 0
            history = deque(maxlen=12)
            if k == 8:
                worlds[r] = {}
                e = [0] * 16
            elif diag:
                donor = arm[0] if len(arm) == 2 else "H"
                original, hist, running, energy, tokens = snapshots[r, k, donor]
                e = original.copy()
                history = hist.copy()
                first = b
                if arm in ("minus", "older"):
                    cell = int(
                        forks[r, k % 4][
                            "recent_cell" if arm == "minus" else "older_cell"
                        ]
                    )
                    assert cell >= 0 and e[cell] > 0
                    e[cell] -= 1
            else:
                e = acquired[r].copy()
            v = [value(e, i) for i in range(0, 16, 4)]
            for count, z in enumerate(group, 1):
                total += 1
                (
                    t,
                    s,
                    before,
                    after,
                    pm,
                    pc,
                    m,
                    c,
                    pulse,
                    pay,
                    stay,
                    left,
                    tie0,
                    tie1,
                    *sites,
                ) = map(int, z[3:])
                assert t == first + count - 1
                best = 2 * tie0 + tie1
                for i in [best ^ 1, best ^ 2, best ^ 3]:
                    if v[i] > v[best]:
                        best = i
                assert best == 2 * pm + pc, (key, t, best, pm, pc)
                if k != 8:
                    assert (
                        energy == before > 0
                        and worlds[r].setdefault(t, z[14:]) == z[14:]
                    )
                    if t == b and arm in ["H", "A"]:
                        snapshots[key] = (
                            e.copy(),
                            history.copy(),
                            running,
                            energy,
                            tokens,
                        )
                    tail = list(history)[-11:]
                    seen = any(u != pm for _, _, _, u in tail)
                    if tag == "A":
                        seen = sum(e[8 * (1 - pm) : 8 * (2 - pm)]) >= 8
                    if tag == "D":
                        seen = any(red for _, red, _, _ in tail)
                    if tag == "H1":
                        seen = True
                    code = 1
                    if len(history) == 12 and running <= -12:
                        n = sum(red for _, red, _, _ in history)
                        if 0 < n < 12:
                            diff = sum(
                                (12 * red - n) * y for _, red, y, _ in history
                            ) - 4 * (k % 2) * n * (12 - n)
                            code += int(diff > 0) - int(diff < 0)
                    row = (
                        (
                            (
                                (sum(energy > x for x in (32, 64, 128)) * 2 + k % 2) * 2
                                + int(seen)
                            )
                            * 3
                            + code
                        )
                        * 3
                        + int(tokens > 0)
                        + int(tokens > 16)
                    )
                    assert row == s, (key, t, row, s)
                    red = m != pm
                    if tag in ["A", "H", "D", "H1"]:
                        assert red == q[panel(r), tag, s]
                    if tag == "K":
                        assert red == (not seen and tokens > 0)
                    if tag == "G":
                        assert not red
                    if not diag:
                        assert red == (t in plans[key])
                    if not red:
                        assert pc == c
                    tokens -= int(red)
                    assert tokens >= 0
                    energy = max(0, energy - 2 - 4 * (k % 2) * red)
                    if not energy:
                        assert (pulse, pay, stay, after) == (2, 0, 0, 0)
                        continue
                side = left ^ m
                food, shadow, flip = sites[side * 3 : side * 3 + 3]
                assert pay == 24 * food - 12
                assert (
                    pulse
                    == food
                    ^ (c if m == (old ^ int(k < 4 and t >= b)) else shadow)
                    ^ pol
                    ^ flip
                )
                j = 8 * m + 4 * c + 2 * pulse
                assert stay == (e[j + 1] > e[j])
                e[j + food] += 1
                v[j // 4] = value(e, j // 4 * 4)
                if k != 8:
                    energy = min(256, max(0, energy + pay * stay))
                    assert energy == after
                    running += (
                        after - before - (history[0][0] if len(history) == 12 else 0)
                    )
                    history.append((after - before, red, pay * stay, m))
            if k == 8:
                assert count == 512
                acquired[r] = e
            elif diag:
                x = copies[r, k % 4, arm]
                prefix = "r" if k < 4 else "s"
                assert count == int(x[prefix + "bouts"]) and energy == int(
                    x[prefix + "energy"]
                )
            else:
                assert count == int(life[key]["bouts"]) and energy == int(
                    life[key]["energy"]
                )
    assert checked == expected
    return total, len(checked)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Assertions required")
    with ProcessPoolExecutor(max_workers=4) as pool:
        results = list(pool.map(check, range(0, 128, 8)))
    print(
        f"Checked {sum(x for x,_ in results):,} attempts in {sum(n for _,n in results):,} histories on 256 roots."
    )
