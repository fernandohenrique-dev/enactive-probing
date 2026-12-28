"""Independent score reconstruction using only two raw measurement streams."""

import csv, gzip, sys
from pathlib import Path
import numpy as np


def check(base, report):
    total = []
    for start in range(0, 128, 8):
        # The mode, visit time and choice are read separately from each branch.
        def rows(name):
            with gzip.open(base / f"{name}-{start:03}.csv.gz", "rt") as f:
                reader = csv.reader(f)
                next(reader)
                for row in reader:
                    yield row

        visits = {}
        for z in rows("lives"):
            if z[5] not in ("A", "H"):
                continue
            root, b, k, first = map(int, [z[0], z[3], z[4], z[19]])
            key = (root, k % 4, z[5])
            d = visits.setdefault(key, {})
            assert k // 4 not in d
            d[k // 4] = b <= first < b + 48
            d["t" + str(k // 4)] = int(z[7]) >= b + 48
        for z in rows("windows"):
            if z[2] not in ("A", "H") or z[3] not in ("0", "48"):
                continue
            k = int(z[1])
            d = visits[int(z[0]), k % 4, z[2]]
            name = "pre" if z[3] == "0" else "R" if k < 4 else "S"
            assert name not in d
            d[name] = int(z[4])
            if name != "pre":
                assert (d[name] >= 0) == d["t" + str(k // 4)]
        assert len(visits) == 8 * 256 * 4 * 2
        for i in range(start, start + 8):
            net = 0
            for r in range(540000 + 256 * i, 540000 + 256 * (i + 1)):
                for k in range(4):
                    for arm, sign in [("H", 1), ("A", -1)]:
                        d = visits[r, k, arm]
                        if 0 <= d["pre"] < 16 and min(d["R"], d["S"]) >= 0:
                            if d[0] and d["R"] > 16 and d["S"] < 16:
                                net += sign
                            elif d[1] and d["S"] > 16 and d["R"] < 16:
                                net -= sign
            total.append(100 * net / 1024)
    vals = np.array(total)
    samples = np.random.default_rng(172016).choice(vals, size=(10000, 128)).mean(axis=1)
    result = np.r_[vals.mean(), np.quantile(samples, [0.025, 0.975])]
    print("Primary H minus A", result, flush=True)
    if report:
        with (report / "intervals.csv").open() as f:
            x = next(
                row
                for row in csv.DictReader(f)
                if row["measure"] == "recognition48 H-A"
            )
        np.testing.assert_allclose(
            result,
            [float(x[k]) for k in ["estimate", "low", "high"]],
            rtol=0,
            atol=1e-12,
        )
        print("All 131,072 pairs and paired interval agree.")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Assertions required")
    here = Path(__file__).parent
    check(
        Path(sys.argv[1]) if len(sys.argv) > 1 else here / "data",
        Path(sys.argv[2]) if len(sys.argv) > 2 else here,
    )
