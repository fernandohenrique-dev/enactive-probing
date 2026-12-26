"""Read-only integrity checks on the Stage 14 archive. Does not import the engine or analysis."""

from pathlib import Path

import numpy as np
import pandas as pd

BASE = Path(__file__).resolve().parents[2] / "experiments/14-exploration-and-viability"
DATA = BASE / "data"


def check(condition, label):
    if not np.all(condition):
        raise ValueError(label)


def audit():
    # Recover root assignments without relying on the experimental report's sort order.
    train = pd.read_csv(DATA / "training.csv.gz")
    practice = train[train.arm == "L"].sort_values("root")
    check(practice.root.to_numpy() == np.arange(200000, 232768), "practice roots")
    test = []
    for path in sorted(DATA.glob("lives-*.csv.gz")):
        chunk = pd.read_csv(path)
        check(chunk.energy.between(0, 256), "reserve bounds")
        check(chunk.area.between(0, 256 * chunk.bouts), "reserve area bounds")
        check(chunk.pay % 12 == 0, "settlement unit")
        check(chunk.death.isin([0, 1, 2]), "death code")
        check((chunk.death == 0) == (chunk.energy > 0), "terminal balance")
        check((chunk.death != 0) | (chunk.bouts == 4096), "truncated survivor")
        check(chunk.bouts.between(1, 4096), "horizon")
        check((chunk.death == 0) == (chunk.final_new >= 0), "dead final assessment")
        # G has no redirects. Its quote cannot affect the history at fixed reserve.
        g = chunk[chunk.arm == "G"].sort_values(["root", "context"])
        check(g.context.to_numpy().reshape(-1, 8) == np.arange(8), "greedy factorial")
        for col in [
            "energy",
            "pay",
            "bouts",
            "area",
            "debit",
            "death",
            "first",
            "final_new",
        ]:
            v = g[col].to_numpy().reshape(-1, 8)
            check(v[:, ::2] == v[:, 1::2], f"greedy price invariance of {col}")
        test.append(
            chunk[chunk.arm.isin(["L", "G", "Y"])][
                [
                    "root",
                    "arm",
                    "context",
                    "old",
                    "polarity",
                    "boundary",
                    "bouts",
                    "death",
                ]
            ]
        )
    t = pd.concat(test).sort_values(["root", "context", "arm"])
    check(
        t.root.to_numpy().reshape(-1, 24) == np.arange(240000, 272768)[:, None],
        "held-out roots",
    )
    check(
        t.context.to_numpy().reshape(-1, 3) == np.tile(np.arange(8), 32768)[:, None],
        "context alignment",
    )
    check(t.arm.to_numpy().reshape(-1, 3) == ["G", "L", "Y"], "arm alignment")
    assignment = t.drop_duplicates("root")
    cells = (2 * assignment.old + assignment.polarity).to_numpy().reshape(128, 256)
    previous_test_matches = (
        cells[:-1] == practice.context.to_numpy().reshape(128, 256)[1:] % 4
    ).all(axis=1)
    print("Adjacent panel assignment matches", previous_test_matches.sum(), "of 127")
    print("Distinct test roots", len(assignment))
    # Decision 33 precedes pulse 33. Even a boundary on 33 cannot inform it.
    early = assignment.boundary.to_numpy() <= 32
    print("Boundaries within the protected 32 bouts", early.sum())
    print("No post-switch observation available at decision 33", (~early).sum())
    forks = pd.read_csv(DATA / "forks.csv.gz").sort_values(["root", "context"])
    check(
        forks.root.to_numpy().reshape(-1, 8) == assignment.root.to_numpy()[:, None],
        "fork roots",
    )
    check(forks.context.to_numpy().reshape(-1, 8) == np.arange(8), "fork ordering")
    d = forks.d.to_numpy().reshape(-1, 8)
    check(d[~early, :4] == d[~early, 4:], "branch cue before first changed pulse")
    # Compute the three registered decision diagnostics from the raw potential outcomes.
    check(forks.d.isin([0, 1]), "binary decision")
    forks["D"] = (forks.X - forks.F) * 100 / 256
    forks["dD"] = forks.d * forks.D
    forks["dI"] = forks.d * (forks.X - forks.M) * 100 / 256
    groups = forks.groupby([(forks.root - 240000) // 256, forks.context])[
        ["D", "d", "dD", "dI"]
    ].mean()
    print(
        "Timing gain and retained evidence",
        (groups.dD - groups.d * groups.D).mean(),
        groups.dI.mean(),
    )
    print("Contexts with matched pre-change decisions", int((~early).sum()) * 4)
    l = t[t.arm == "L"]
    print(
        "Full learner end states (alive, pre-pulse, settlement)", np.bincount(l.death)
    )
    # A world cannot reveal the changed mapping before the first affected observation.
    v = l.bouts.to_numpy().reshape(-1, 8)
    limit = assignment.boundary.to_numpy()[:, None]
    check(
        np.minimum(v[:, :4], limit) == np.minimum(v[:, 4:], limit),
        "pre-boundary lifetime",
    )
    print("Greedy price pairs", len(t) // 6)
    print("Paired true/sham prefixes checked by capped lifetime", v.size // 2)
    b = t.bouts.to_numpy().reshape(-1, 3)
    print(
        "Lifetime points L-G, L-Y",
        100 * (b[:, 1, None] - b[:, [0, 2]]).mean(axis=0) / 4096,
    )
    # Count starts, including the fatal attempt, directly from end-of-bout survival.
    counts = pd.read_csv(BASE / "survival.csv")
    check(counts.bouts.to_numpy() == np.arange(1, 4097), "survival clock")
    for k in range(8):
        values = counts[f"L_{k}"].to_numpy()
        check(np.diff(values) <= 0, "survival monotonicity")
        check(
            v[:, k].sum() == 32768 + values[:-1].sum(), "restricted lifetime identity"
        )
        check(values[-1] == (l[l.context == k].death == 0).sum(), "end survival")
    print("All eight L survival curves reconcile with summed lifetime.")


if __name__ == "__main__":
    audit()
