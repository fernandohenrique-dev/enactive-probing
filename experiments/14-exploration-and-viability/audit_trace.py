"""Independent reconstruction of the sixteen full trace roots, including deaths."""

import csv, gzip, sys
from pathlib import Path
from itertools import groupby
from collections import deque
import pandas as pd

base = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent / "data"


def rows(name):
    with gzip.open(base / f"{name}.csv.gz", "rt") as f:
        yield from csv.reader(f)


def trace():
    lives = pd.read_csv(base / "lives-000.csv.gz", nrows=20480)
    first = lives.groupby("old").root.unique()
    sample = set(int(r) for group in first for r in sorted(group)[:8])
    life = {
        (r.root, r.context, r.arm): r
        for r in lives[lives.root.isin(sample)].itertuples()
    }
    q = {
        (r.arm, r.epoch, r.state): int(r.q1 > r.q0 and r.state % 3 != 0)
        for r in pd.read_csv(base / "tables.csv.gz", nrows=1296).itertuples()
    }
    forks = {
        (r.root, r.context): r
        for r in pd.read_csv(base / "forks.csv.gz", nrows=2048).itertuples()
    }
    stream = rows("trace")
    next(stream)
    checked = set()
    worlds = {}
    acquired = {}
    total = 0
    for key, group in groupby(stream, lambda row: (int(row[0]), int(row[1]), row[2])):
        root, k, a = key
        assert root in sample and key not in checked
        checked.add(key)
        reference = life[root, 0, "L"]
        old, pol, boundary = reference.old, reference.polarity, reference.boundary
        protected = a in ("A", "B")
        diag = a in ("F", "X", "M")
        if a == "A":
            worlds[root] = {}
            initial = [0] * 16
            errors = deque(maxlen=16)
        else:
            initial, errors = diagnostic if diag else acquired[root]
            initial = initial.copy()
            errors = errors.copy()
        energy = 64 + 128 * ((k // 2) % 2)
        tokens = 64
        start = 33 if diag else 1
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
            assert t == start + count - 1
            if a != "A":
                assert worlds[root].setdefault(t, row[14:]) == row[14:]
            if not protected:
                assert before == energy > 0
                if a[0] in "LEP" or diag:
                    alt = sum(initial[8 * (1 - pm) : 8 * (2 - pm)])
                    e = 0 if a[0] == "E" else sum(energy > v for v in [32, 64, 128])
                    price = 0 if a[0] == "P" else k % 2
                    idx = (
                        (
                            ((e * 2 + price) * 2 + int(sum(errors) >= 3.2)) * 3
                            + int(alt >= 8)
                            + int(alt >= 32)
                        )
                        * 3
                        + int(tokens > 0)
                        + int(tokens > 16)
                    )
                    assert idx == s
                    action = q[
                        "L" if diag else a[0], 64 if a.endswith("64") else 256, s
                    ]
                    if diag and t == 33:
                        assert action == forks[root, k].d
                        action = int(a != "F")
                        if a == "X":
                            redirect = row[3:]
                        if a == "M":
                            assert redirect == row[3:]
                    assert action == (m != pm)
                if a == "G":
                    assert (m, c) == (pm, pc)
                if m != pm:
                    tokens -= 1
                energy = max(0, energy - 2 - 4 * (k % 2) * (m != pm))
                if not energy:
                    assert (pulse, pay, stay, after) == (2, 0, 0, 0)
                    continue
            side = m ^ left
            food, shadow, flip = sites[3 * side : 3 * side + 3]
            control = old ^ int(k < 4 and t >= boundary)
            assert pulse == food ^ (c if m == control else shadow) ^ pol ^ flip
            assert pay == 24 * food - 12
            offset = 8 * m + 4 * c + 2 * pulse
            bad, good = initial[offset : offset + 2]
            assert stay == int(good > bad), (key, t, bad, good)
            if not (a == "M" and t == 33):
                errors.append((food - (good + 1) / (good + bad + 2)) ** 2)
                initial[offset + food] += 1
            if not protected:
                energy = min(256, max(0, energy + stay * pay))
                assert energy == after
        if a == "A":
            assert count == 512
            acquired[root] = initial, errors
        elif a == "B":
            assert count == 32
            diagnostic = initial, errors
        elif diag:
            assert count == getattr(forks[root, k], a)
        else:
            assert count == life[key].bouts and energy == life[key].energy
    assert len(checked) == 16 * (1 + 8 * 14)
    print(
        f"Validated {total:,} records, {len(checked)} histories across {len(sample)} roots."
    )


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Assertions required")
    trace()
