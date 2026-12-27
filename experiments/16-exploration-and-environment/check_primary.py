"""Independently reproduce A minus P directly from assigned life records."""

import csv
import gzip
import sys
from pathlib import Path
import numpy as np

here = Path(__file__).parent
base = Path(sys.argv[1]) if len(sys.argv) > 1 else here / "data"
report = Path(sys.argv[2]) if len(sys.argv) > 2 else here
if not __debug__:
    raise RuntimeError("Assertions required")
a = np.zeros((128, 256, 8, 2), dtype=int)
deaths = np.zeros((2, 3), dtype=int)
for p in sorted(base.glob("lives-*.csv.gz")):
    with gzip.open(p, "rt") as f:
        r = csv.reader(f)
        head = next(r)
        assert [head[i] for i in (0, 4, 5, 7, 8)] == [
            "root",
            "context",
            "arm",
            "bouts",
            "death",
        ]
        for line in r:
            if line[5] not in ("A", "P"):
                continue
            panel, root = divmod(int(line[0]) - 440000, 256)
            i = int(line[5] == "P")
            key = (panel, root, int(line[4]), i)
            assert not a[key]
            a[key] = int(line[7])
            deaths[i, int(line[8])] += 1
assert a.min() > 0 and a.max() <= 4096
print(deaths, a.mean((0, 1, 2)))
d = (a[..., 0] - a[..., 1]).mean((1, 2)) * 100 / 4096
draw = np.random.default_rng(162016).choice(d, size=(10000, 128)).mean(1)
print("Primary:", d.mean(), np.quantile(draw, [0.025, 0.975]))
print("By branch:", (a[..., 0] - a[..., 1]).reshape(-1, 2, 4).mean((0, 2)) * 100 / 4096)
with (report / "intervals.csv").open() as source:
    result = next(row for row in csv.reader(source) if row[0] == "A minus P")
np.testing.assert_allclose(
    np.asarray(result[1:], dtype=float),
    np.r_[d.mean(), np.quantile(draw, [0.025, 0.975])],
    rtol=0,
    atol=1e-12,
)
print("Primary estimate and interval agree.")
