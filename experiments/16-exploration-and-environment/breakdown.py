"""Descriptive breakdown of the prespecified comparisons. No additional tests."""

from pathlib import Path
import sys
import numpy as np
import pandas as pd

base = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent
if not __debug__:
    raise RuntimeError("Assertions required")
c = pd.read_csv(base / "effects.csv.gz")
f = pd.read_csv(
    base / "decisions.csv.gz",
    usecols=["root", "context", "offset", "reason", "code", "n"],
)
a = c[c.donor == 0].merge(
    f[(f.offset == 12) & (f.context < 4)], on=["root", "context"], validate="one_to_one"
)
assert len(a) == 131072
a = a[a.pattern.isin([10, 12])].copy()
assert a.complete.all()
a["class"] = a.pattern.map({10: "1010", 12: "1100"})
a["waived_R"] = (a.RW_end - a.energy <= -12).astype(int)
a["waived_S"] = (a.SW_end - a.energy <= -12).astype(int)
a["response"] = np.select(
    [a.n == 0, a.n == 12, a.code == 1, a.code == 0, a.code == 2],
    ["only ordinary", "only redirected", "tied", "redirects lower", "ordinary lower"],
    default="invalid",
)
assert not (a.response == "invalid").any()
keys = ["class", "price", "waived_R", "waived_S", "response"]
a.groupby(keys).size().rename("prefixes").to_csv(base / "breakdown.csv")
print(a.groupby(["class", "waived_R", "waived_S"]).size())
print(a.groupby(["class", "response"]).size())
print(a.groupby(["class", "price", "waived_R", "waived_S"]).size())
