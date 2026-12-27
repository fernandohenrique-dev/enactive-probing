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


def trace(start):
    suffix = f"{start:03}"

    def panel(r):
        return (r - 340000) // 256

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
                if arm == "A":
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
                    if tag in "TBN":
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
                    if arm != "A":
                        assert worlds[root].setdefault(t, row[14:]) == row[14:]
                        assert before == energy > 0
                        if arm == "T" and (root, k, t - boundary) in forks:
                            snapshots[root, k, t - boundary] = (
                                evidence.copy(),
                                history.copy(),
                                running,
                                energy,
                                tokens,
                            )
                        if tag in "TLBN" or diag:
                            alt = sum(evidence[8 * (1 - pm) : 8 * (2 - pm)])
                            price = k % 2
                            e = (energy > 32) + (energy > 64) + (energy > 128)
                            if tag == "L":
                                coord = (
                                    ((e * 2 + price) * 2 + int(running / 16 >= 0.2)) * 3
                                    + int(alt >= 8)
                                    + int(alt >= 32)
                                )
                            else:
                                code = 1
                                if len(history) == 12:
                                    code = (
                                        (
                                            int(running / 12 >= 0.10)
                                            + int(running / 12 >= 0.20)
                                        )
                                        if tag == "B"
                                        else (int(running > -12) + int(running >= 12))
                                    )
                                coord = ((e * 2 + price) * 2 + int(alt >= 8)) * 3 + code
                            assert (
                                coord * 3 + int(tokens > 0) + int(tokens > 16) == s
                            ), (key, t, s, running)
                            action = q[
                                panel(root),
                                "T" if diag else tag,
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
                    if arm != "A":
                        energy = min(256, max(0, energy + stay * pay))
                        assert after == energy
                    if tag in "TN" or diag:
                        value = after - before + (fee if tag == "N" else 0)
                    else:
                        value = (food - (good + 1) / (good + bad + 2)) ** 2
                    running += value - (
                        history[0] if len(history) == history.maxlen else 0
                    )
                    history.append(value)
                if arm == "A":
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
