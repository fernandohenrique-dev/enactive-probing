"""Independently replay all 256 traced roots, including each eligible future."""

import csv
import gzip
import sys
from pathlib import Path
from itertools import groupby
from collections import deque
from concurrent.futures import ProcessPoolExecutor

base = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent / "data"


def rows(name):
    with gzip.open(base / f"{name}.csv.gz", "rt") as source:
        yield from csv.DictReader(source)


def shuffle(pay, root, t):
    mask = (1 << 64) - 1
    state = 0x1601000000000000 ^ (root << 12) ^ (t - 1)
    for n in range(12, 1, -1):
        while True:
            state = (state + 0x9E3779B97F4A7C15) & mask
            z = state
            z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & mask
            z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & mask
            z ^= z >> 31
            if z >= (1 << 64) % n:
                break
        j = z % n
        pay[n - 1], pay[j] = pay[j], pay[n - 1]


def trace(start):
    suffix = f"{start:03}"

    def panel(r):
        return (r - 440000) // 256

    sample = {}
    for r in rows("lives-" + suffix):
        root = int(r["root"])
        key = panel(root), r["old"]
        sample[key] = min(root, sample.get(key, root))
    sample = set(sample.values())
    assert len(sample) == 64
    life = {
        (int(r["root"]), int(r["context"]), r["arm"]): r
        for r in rows("lives-" + suffix)
        if int(r["root"]) in sample
    }
    q = {
        (int(r["controller"]), r["arm"], int(r["epoch"]), int(r["state"])): int(
            float(r["q1"]) > float(r["q0"]) and int(r["state"]) % 3 != 0
        )
        for r in rows("tables")
        if start <= int(r["controller"]) < start + 32
    }
    forks = {
        (int(r["root"]), int(r["context"]), int(r["offset"])): r
        for r in rows("forks-" + suffix)
        if int(r["root"]) in sample and r["reason"] == "0"
    }
    expected = (
        set(life)
        | {(r, 8, "A") for r in sample}
        | {(r, k, a + str(o)) for r, k, o in forks for a in "FXM"}
    )
    checked = set()
    total = 0
    for shard in range(start, start + 32, 8):
        worlds = {}
        acquired = {}
        snapshots = {}
        with gzip.open(base / f"trace-{shard:03}.csv.gz", "rt") as source:
            stream = csv.reader(source)
            next(stream)
            for key, group in groupby(
                stream, lambda row: (int(row[0]), int(row[1]), row[2])
            ):
                root, k, arm = key
                assert key in expected and key not in checked
                checked.add(key)
                ref = life[root, 0, "T"]
                old, pol, boundary = map(
                    int, [ref["old"], ref["polarity"], ref["boundary"]]
                )
                tag = arm[0]
                diag = tag in "FXM"
                energy = 64 + 128 * ((k // 2) % 2)
                tokens = 64
                first = 1
                if k == 8:
                    worlds[root] = {}
                    evidence = [0] * 16
                    history = deque(maxlen=16)
                    running = 0.0
                elif diag:
                    point = root, k, int(arm[1:])
                    first = boundary + point[2]
                    original, hist, running, energy, tokens = snapshots[point]
                    evidence = original.copy()
                    history = hist.copy()
                else:
                    original, hist, running = acquired[root]
                    evidence = original.copy()
                    history = hist.copy()
                    if tag in "TNAPC":
                        history = deque(maxlen=12)
                        running = 0.0
                for count, row in enumerate(group, 1):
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
                    ) = map(int, row[3:])
                    assert t == first + count - 1
                    fee = 4 * (k % 2) * (m != pm)
                    if k != 8:
                        assert worlds[root].setdefault(t, row[14:]) == row[14:]
                        assert before == energy > 0
                        if arm == "A" and (root, k, t - boundary) in forks:
                            snapshots[root, k, t - boundary] = (
                                evidence.copy(),
                                history.copy(),
                                running,
                                energy,
                                tokens,
                            )
                        if tag in "TNAPC" or diag:
                            alt = sum(evidence[8 * (1 - pm) : 8 * (2 - pm)])
                            price = k % 2
                            e = (energy > 32) + (energy > 64) + (energy > 128)
                            code = 1
                            if len(history) == 12:
                                if tag in "TN":
                                    code = int(running > -12) + int(running >= 12)
                                elif running <= -12 and arm != "A0":
                                    red = [r for _, r, y in history]
                                    settlements = [y for _, r, y in history]
                                    n = sum(red)
                                    if tag == "C":
                                        code = 0 if running + 4 * price * n > -12 else 2
                                    elif 0 < n < 12:
                                        if arm in ("P", "P64", "Api"):
                                            shuffle(settlements, root, t)
                                            x = sum(settlements[:n])
                                        else:
                                            x = sum(
                                                r * y for r, y in zip(red, settlements)
                                            )
                                        diff = (
                                            12 * x
                                            - n * sum(settlements)
                                            - 4 * price * n * (12 - n)
                                        )
                                        code = 1 + int(diff > 0) - int(diff < 0)
                            coord = ((e * 2 + price) * 2 + int(alt >= 8)) * 3 + code
                            assert (
                                coord * 3 + int(tokens > 0) + int(tokens > 16) == s
                            ), (key, t, s, running)
                            action = q[
                                panel(root),
                                "A" if diag else tag,
                                64 if arm.endswith("64") else 256,
                                s,
                            ]
                            if diag and t == first:
                                assert action == int(forks[point]["d"])
                                action = int(tag != "F")
                                if tag == "X":
                                    redirect = row[3:]
                                if tag == "M":
                                    assert redirect == row[3:]
                            assert action == (m != pm)
                        if arm == "G":
                            assert (m, c) == (pm, pc)
                        tokens -= int(m != pm)
                        energy = max(0, energy - 2 - fee)
                        if not energy:
                            assert (pulse, pay, stay, after) == (2, 0, 0, 0)
                            continue
                    side = m ^ left
                    food, shadow, flip = sites[3 * side : 3 * side + 3]
                    control = old ^ int(k < 4 and t >= boundary)
                    assert pulse == food ^ (c if m == control else shadow) ^ pol ^ flip
                    assert pay == 24 * food - 12
                    j = 8 * m + 4 * c + 2 * pulse
                    bad, good = evidence[j : j + 2]
                    assert stay == int(good > bad)
                    if not (tag == "M" and t == first):
                        evidence[j + food] += 1
                    if k != 8:
                        energy = min(256, max(0, energy + stay * pay))
                        assert after == energy
                    if k != 8 and (tag in "TNAPC" or diag):
                        delta = after - before + (fee if tag == "N" else 0)
                        running += delta - (history[0][0] if len(history) == 12 else 0)
                        history.append((delta, m != pm, stay * pay))
                if k == 8:
                    assert count == 512
                    acquired[root] = evidence, history, running
                elif diag:
                    assert count == int(forks[point][tag])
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
        stats = list(pool.map(trace, range(0, 128, 32)))
    print(
        f"Verified {sum(n for n,_ in stats):,} records in {sum(k for _,k in stats):,} histories on 256 roots."
    )
