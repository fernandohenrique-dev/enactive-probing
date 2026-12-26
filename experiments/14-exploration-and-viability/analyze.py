"""Verify Stage 14 archives and compute paired whole-controller intervals."""

import sys
from pathlib import Path
import pandas as pd
import numpy as np

BASE = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent / "data"
ARMS = ["L", "Y", "G", "E", "P", "R", "S", "L64", "E64", "P64"]
N = 32768
H = 4096
CTX = [f"{b}/{e}/{p}" for b in ("true", "sham") for e in (64, 192) for p in (0, 4)]


def read(name, **kwargs):
    return pd.read_csv(BASE / (name + ".csv.gz"), **kwargs)


def require(x):
    if not np.all(x):
        raise ValueError("Archive invariant failed")


def table(header, rows):
    print("| " + " | ".join(header.split()) + " |")
    print("|" + "---|" * len(header.split()))
    for row in rows:
        assert len(row) == len(header.split())
        print(
            "| "
            + " | ".join(f"{x:.3f}" if isinstance(x, float) else str(x) for x in row)
            + " |"
        )
    print()


def training():
    a = read("training")
    q = read("tables")
    assert len(a) == N * 3 and len(q) == 128 * 3 * 3 * 144
    require(a.root.values.reshape(-1, 3) == np.arange(200000, 232768)[:, None])
    require(a.arm.values.reshape(-1, 3) == ["L", "E", "P"])
    for col in ["old", "polarity", "context", "boundary"]:
        x = a[col].values.reshape(-1, 3)
        require(x == x[:, 0:1])
    a["controller"] = (a.root - 200000) // 256
    require(a.groupby(["controller", "arm", "old", "polarity", "context"]).size() == 8)
    assert not q.duplicated(["controller", "arm", "epoch", "state"]).any()
    require(q.loc[q.epoch == 0, ["n0", "n1", "q0", "q1", "occupancy"]] == 0)
    require(q.loc[q.state % 3 == 0, "n1"] == 0)
    require(q.loc[q.n0 == 0, "q0"] == 0)
    require(q.loc[q.n1 == 0, "q1"] == 0)
    for epoch in [64, 256]:
        expected = (
            a[(a.root - 200000) % 256 < epoch]
            .groupby(["controller", "arm"])[["bouts", "slots"]]
            .sum()
        )
        got = q[q.epoch == epoch].groupby(["controller", "arm"])[["n0", "n1"]].sum()
        require(expected.bouts == got.n0 + got.n1)
        require(expected.slots == got.n1)
    return q


def audit_slots(l, slots):
    require(
        l[["root", "context", "arm"]].values == slots[["root", "context", "arm"]].values
    )
    count = slots.times.str.count(r"\.")
    require(count == l.tokens)
    # A late burst can exhaust all tokens without redirecting from the start.
    l["immediate"] = (
        l.redirect == np.minimum(64, l.bouts)
    ) & slots.times.str.fullmatch(r"(?:1\.)+")
    for idx in [0, 1, 2, 3, 4, 5, 7, 8, 9]:
        selected = l.arm == ARMS[idx]
        times = slots.times[selected]
        assert (times.str.count(r"\.") == l.redirect[selected]).all()
    # Compare every realized yoke to the donor prefix, including donor or recipient death.
    key = ["root", "context"]
    donor = slots[slots.arm == "L"].set_index(key).times
    y = l[l.arm == "Y"]
    planned = donor.loc[pd.MultiIndex.from_arrays([y.donor, y.context])]
    ytimes = slots[slots.arm == "Y"].times
    for plan, got, h in zip(planned, ytimes, y.bouts):
        assert plan.startswith(got)
        if got != plan:
            t = sum(int(n, 16) for n in got.split(".")[:-1])
            assert t <= h < t + int(plan[len(got) :].split(".")[0], 16)
    return planned.str.count(r"\.").values - count[y.index].values


def audit_scores(l, s):
    init = s[s.t == 0].set_index("root")
    assert len(init) == 8192 and init.index.is_unique
    require(l.initial_new == l.root.map(init.new))
    require(s.minor + s.major == s.stay + s.leave)
    require(s[["minor", "major", "stay", "leave", "new"]].values <= 32)
    groups = []
    for t in [64, 256, 1024, H]:
        alive = (l.bouts > t) | ((l.bouts == t) & (l.death == 0))
        current = s[s.t == t]
        require(
            current[["root", "context", "arm"]].values
            == l.loc[alive, ["root", "context", "arm"]].values
        )
        if t == H:
            require(current.new.values == l.loc[alive, "final_new"].values)
        groups.append(
            current.groupby(["arm", "t"]).agg(
                n=("root", "size"),
                minor=("minor", "sum"),
                major=("major", "sum"),
                stay=("stay", "sum"),
                leave=("leave", "sum"),
                coverage=("coverage", "sum"),
                new=("new", "sum"),
            )
        )
    return pd.concat(groups)


def panels(q):
    arrays = {}
    score = []
    curves = []
    unused = []
    for start in range(0, 128, 32):
        name = f"{start:03}"
        l = read("lives-" + name)
        assert len(l) == 8192 * 8 * 10
        assert not l.duplicated(["root", "context", "arm"]).any()
        require(l.arm.isin(ARMS) & l.context.between(0, 7))
        require(l.bouts.between(1, H) & l.boundary.between(1, 256))
        require(l.death.isin([0, 1, 2]) & ((l.death == 0) == (l.energy > 0)))
        require((l.death > 0) | (l.bouts == H))
        require((l.final_new == -1) == (l.death > 0))
        require(
            (l["first"] == 0)
            | ((l["first"] >= l.boundary) & (l["first"] <= l.bouts - (l.death == 1)))
        )
        require(
            l.energy
            == 64 + 128 * ((l.context // 2) % 2) - l.debit + l.pay - l.spill + l.loss
        )
        l["tokens"] = l.neither + l.marker + l.command + l.both
        l["redirect"] = l.marker + l.both
        l["quote"] = 2 * l.bouts + 4 * (l.context % 2) * l.redirect
        require(l.tokens.between(0, 64) & (l.debit <= l.quote))
        require((l.debit == l.quote) | (l.death == 1))
        require((l.arm == "S") | (l.tokens == l.redirect))
        require(l.loc[l.arm == "G", "tokens"] == 0)
        require(l.loc[l.arm.isin(["R", "S"]) & (l.death == 0), "tokens"] == 64)
        unused.append(audit_slots(l, read("slots-" + name, keep_default_na=False)))
        score.append(audit_scores(l, read("scores-" + name)))
        # Curves count all deaths through each bout, including fatal last bouts.
        deaths = l[l.death > 0].groupby(["arm", "context", "bouts"]).size()
        curves.append(deaths)
        l["controller"] = (l.root - 240000) // 256
        for epoch in [64, 256]:
            actual = (
                q[q.controller.between(start, start + 31) & (q.epoch == epoch)]
                .groupby(["controller", "arm"])
                .occupancy.sum()
            )
            expected = (
                l[
                    l.arm.isin(
                        ["L", "E", "P"] if epoch == 256 else ["L64", "E64", "P64"]
                    )
                ]
                .groupby(["controller", "arm"])
                .bouts.sum()
            )
            require(actual.values == expected.values)
        l.arm = pd.Categorical(l.arm, ARMS, ordered=True)
        l = l.sort_values(["root", "context", "arm"])

        def shape(key):
            return l[key].values.reshape(8192, 8, 10)

        require(
            shape("root")
            == np.arange(240000 + 256 * start, 240000 + 256 * (start + 32))[
                :, None, None
            ]
        )
        for key in ["old", "polarity", "boundary"]:
            require(shape(key) == shape(key)[:, :1, :1])
        cell = 2 * shape("old")[:, 0, 0] + shape("polarity")[:, 0, 0]
        for x in range(4):
            require((cell.reshape(32, 256) == x).sum(1) == 64)
            pair = np.flatnonzero(cell == x).reshape(-1, 2)
            require(shape("donor")[pair, :, 1] == shape("root")[pair[:, ::-1], :, 0])
        for key in l.columns:
            if key not in ("root", "context", "arm", "donor", "controller"):
                arrays.setdefault(key, []).append(shape(key).astype(np.int32))
        del l
    x = {key: np.concatenate(parts) for key, parts in arrays.items()}
    x["switch"] = 100.0 * (
        (x["initial_new"] < 16) & (x["first"] > 0) & (x["final_new"] > 16)
    )
    x["v"] = x["bouts"] * (100 / H)
    deaths = (
        pd.concat(curves)
        .groupby(level=[0, 1, 2])
        .sum()
        .unstack(fill_value=0)
        .reindex(columns=range(1, H + 1), fill_value=0)
    )
    survival = N - deaths.cumsum(axis=1)
    curves = survival.T
    curves.columns = [f"{arm}_{ctx}" for arm, ctx in curves.columns]
    curves.to_csv(OUT / "survival.csv")
    for idx, arm in enumerate(ARMS):
        require(survival.loc[arm][H].values == (x["death"][:, :, idx] == 0).sum(axis=0))
    dashboard = []
    for i, a in enumerate(ARMS):
        surv = survival.loc[a]
        for k in range(9):
            sl = slice(None) if k == 8 else [k]
            curve = surv.iloc[sl].mean(axis=0)
            dashboard.append(
                [
                    i,
                    k,
                    x["v"][:, sl, i].mean(),
                    x["redirect"][:, sl, i].mean(),
                    x["switch"][:, sl, i].mean(),
                    100,
                    *list(curve.iloc[63::64] * 100 / N),
                ]
            )
    np.savetxt(OUT / "dashboard.csv", dashboard, delimiter=",", fmt="%.8f")
    return x, pd.concat(score).groupby(level=[0, 1]).sum(), np.concatenate(unused)


def means(a):
    return a.reshape(128, -1).mean(axis=1)


def tests(x):
    metrics = {}
    v = x["v"]
    for i, a in enumerate(ARMS):
        metrics["Lifetime " + a] = means(v[:, :, i])
        if i:
            metrics["L minus " + a] = means(v[:, :, 0] - v[:, :, i])
    for j, branch in enumerate(["True", "Sham"]):
        for i in [2, 5, 6]:
            metrics[f"Exploratory {branch} L minus {ARMS[i]}"] = means(
                v[:, 4 * j : 4 * j + 4, 0] - v[:, 4 * j : 4 * j + 4, i]
            )
    dy = v[:, :, 0] - v[:, :, 1]
    old = x["old"][:, 0, 0]
    for i, name in enumerate(["A→B", "B→A"]):
        metrics[name] = means(dy[old == i])
    metrics["Direction gap"] = metrics["A→B"] - metrics["B→A"]
    for j, name in enumerate(CTX):
        metrics[name] = means(dy[:, j])
    for name, sl in [
        ("Reversal", slice(4)),
        ("Sham", slice(4, 8)),
        ("Low reserve", [0, 1, 4, 5]),
        ("High reserve", [2, 3, 6, 7]),
        ("Free redirect", slice(0, 8, 2)),
        ("Paid redirect", slice(1, 8, 2)),
    ]:
        metrics[name] = means(dy[:, sl])
    metrics["Price × reserve"] = means(
        (dy[:, 1::4] - dy[:, ::4]) - (dy[:, 3::4] - dy[:, 2::4])
    )
    switched = x["switch"][:, :4] - x["switch"][:, 4:]
    metrics["Discovery L minus R"] = means(switched[:, :, 0] - switched[:, :, 5])
    f = read("forks").sort_values(["root", "context"])
    require(f.root.values.reshape(-1, 8) == np.arange(240000, 272768)[:, None])
    require(f.context.values.reshape(-1, 8) == np.arange(8))
    require(f[["F", "X", "M"]].values >= 1)
    require(f[["F", "X", "M"]].values <= 256)

    def get(col):
        return f[col].values.reshape(128, 256, 8)

    d = get("d")
    D = (get("X") - get("F")) * 100 / 256
    I = (get("X") - get("M")) * 100 / 256
    metrics["Timing gain"] = ((d * D).mean(1) - d.mean(1) * D.mean(1)).mean(1)
    metrics["Retained evidence"] = means(d * I)
    for name, lo, hi in [
        ("Reserve", [0, 1, 4, 5], [2, 3, 6, 7]),
        ("Price", [0, 2, 4, 6], [1, 3, 5, 7]),
    ]:
        delta = d[:, :, hi] - d[:, :, lo]
        metrics[name + " flip"] = 100 * means(abs(delta))
        metrics[name + " follow to redirect"] = 100 * means(delta == 1)
        metrics[name + " redirect to follow"] = 100 * means(delta == -1)
    rng = np.random.Generator(np.random.PCG64(142016))
    indices = rng.integers(128, size=(10000, 128))
    weights = np.array([np.bincount(row, minlength=128) for row in indices]) / 128
    matrix = np.column_stack(list(metrics.values()))
    bounds = np.percentile(weights @ matrix, [2.5, 97.5], axis=0, method="linear")
    return dict(zip(metrics, zip(matrix.mean(0), *bounds))), f


def report(x, scores, unused, q, ci, f):
    print("# Stage 14 · Learned exploration under finite reserves\n")
    print(
        "[Approved design](DESIGN.md) · [Interpretation and audit](NOTES.md) · [Survival counts](survival.csv) · [Analysis](analyze.py)\n"
    )
    print(
        "128 independently trained controllers per variant, 256 held-out roots per controller, eight paired contexts. Every arm includes all 262,144 assigned lives, including deaths. Intervals use the same 10,000 whole-controller draws. Lifetime is expressed as a percentage of 4,096 bouts started alive. Differences are percentage points.\n"
    )
    print("## Decision checks\n")
    rows = []
    for name, margin in [
        ("L minus Y", 2),
        ("L minus G", 0),
        ("Timing gain", 0),
        ("L minus E", 0),
        ("Reserve flip", 0),
        ("L minus P", 0),
        ("Price flip", 0),
        ("Retained evidence", 0),
        ("L minus R", 0),
        ("L minus S", 0),
        ("L minus R", -2),
        ("L minus S", -2),
        ("A→B", 0),
        ("B→A", 0),
        ("Direction gap", 5),
        ("Discovery L minus R", -5),
    ]:
        est, lo, hi = ci[name]
        if name == "Direction gap":
            rule = "within ±5"
            verdict = (
                "Inside"
                if lo > -5 and hi < 5
                else ("Outside" if lo >= 5 or hi <= -5 else "Inconclusive")
            )
        else:
            rule = f"above {margin}"
            verdict = (
                "Pass" if lo > margin else ("Miss" if hi <= margin else "Inconclusive")
            )
        rows.append([name, rule, est, lo, hi, verdict])
    table("Measure Criterion Estimate Lower Upper Individual-check", rows)
    print(
        "Checks use unrounded bounds. The first three must all pass. Later mechanisms are exploratory after a failed gate. Discovery is true minus sham retained switching.\n"
    )
    print("## Lifetime and energy per assigned life\n")
    print(
        "L uses all inputs, Y exchanges schedules, G follows, E lacks direct reserve, P lacks direct price, R redirects in random slots, S balances scheduled sites. The 64 suffix denotes a frozen intermediate table. G also represents epoch zero. Area is the reserve sum divided by the full horizon. Quote includes all attempted base charges and surcharges. Loss is the magnitude clipped below zero at settlement.\n"
    )
    rows = []
    for i, a in enumerate(ARMS):

        def avg(key):
            return x[key][:, :, i].mean()

        death = x["death"][:, :, i]
        rows.append(
            [
                a,
                avg("bouts"),
                avg("v"),
                100 * (death == 0).mean(),
                (death == 1).sum(),
                (death == 2).sum(),
                avg("area") / H,
                *[
                    avg(key)
                    for key in ["energy", "quote", "debit", "pay", "spill", "loss"]
                ],
            ]
        )
    table(
        "Arm Bouts Lifetime% End% Pre-pulse-deaths Payoff-deaths Area Final Quote Debit Payoff Spill Loss",
        rows,
    )
    print("## Lifetime by context\n")
    table(
        "Branch/reserve/price " + " ".join(ARMS),
        ([name, *x["v"][:, j].mean(axis=0)] for j, name in enumerate(CTX)),
    )
    print("## Redirects and proposal changes\n")
    print(
        "The first four columns after the arm count attempts including fatal debits. Slots include exact matches and command-only changes in S. Redirects change marker. Rates per 1,000 bouts use pooled exposure or equal life weights.\n"
    )
    rows = []
    for i, a in enumerate(ARMS):
        z = x["redirect"][:, :, i]
        t = x["bouts"][:, :, i]
        tokens = x["tokens"][:, :, i]
        rows.append(
            [
                a,
                *[
                    x[key][:, :, i].sum()
                    for key in ["neither", "marker", "command", "both"]
                ],
                tokens.mean(),
                z.mean(),
                (tokens == 64).sum(),
                (z == 0).sum(),
                1000 * z.sum() / t.sum(),
                1000 * (z / t).mean(),
                (z * 4 * (np.arange(8) % 2)).mean(),
                x["ordinary"][:, :, i].mean(),
            ]
        )
    table(
        "Arm Neither Marker-only Command-only Both Slots Redirects Exhausted No-redirect Pooled Equal Surcharge Ordinary-switches",
        rows,
    )
    print(
        f"Y had {unused.sum():,} unused donor slots across {(unused>0).sum():,} recipient lives. Donor schedules end at donor death. Only the recipient’s surviving opportunities can be used.\n"
    )
    print("## Learning and occupancy\n")
    print(
        "Eligible counts include every live decision with a token. Both-sampled, unseen and tie shares condition on eligibility. State counts include exhausted states and omit structurally masked bins. Always-redirect counts lives redirecting from bout one through exhaustion or earlier death.\n"
    )
    rows = []
    for i in [0, 3, 4, 7, 8, 9]:
        a = ARMS[i]
        z = q[(q.arm == a[0]) & (q.epoch == (64 if a.endswith("64") else 256))]
        if a[0] == "E":
            z = z[z.state < 36]
        if a[0] == "P":
            z = z[(z.state // 18) % 2 == 0]
        n = x["eligible"][:, :, i].sum()
        rows.append(
            [
                a,
                n,
                *[
                    100 * x[key][:, :, i].sum() / n
                    for key in ["sampled", "unseen", "ties"]
                ],
                (z.occupancy > 0).sum(),
                (z.n0 == 0).sum(),
                ((z.n1 == 0) & (z.state % 3 != 0)).sum(),
                x["immediate"][:, :, i].sum(),
            ]
        )
    table(
        "Arm Eligible Both-sampled% Unseen% Tie% Occupied-controller-states Untried-follow Untried-redirect Always-redirect",
        rows,
    )
    print("## Revisit and retention\n")
    print(
        "Each row partitions 131,072 lives. Discovery here requires a completed new-site probe on or after the boundary. Retention also requires initial old preference, final new preference and survival. Delay is measured from the boundary among completed revisits only.\n"
    )
    rows = []
    for i, a in enumerate(ARMS):
        for j, b in enumerate(["True", "Sham"]):

            def get(key):
                return x[key][:, 4 * j : 4 * j + 4, i]

            dead = get("death") > 0
            before = dead & (get("bouts") < get("boundary"))
            visit = get("first") > 0
            retained = get("switch") > 0
            groups = [
                before,
                dead & ~before & ~visit,
                dead & visit,
                ~dead & ~retained,
                retained,
            ]
            require(sum(g.astype(int) for g in groups) == 1)
            rows.append(
                [
                    a,
                    b,
                    *[g.sum() for g in groups],
                    (~visit).sum(),
                    (
                        (get("first") - get("boundary"))[visit].mean()
                        if visit.any()
                        else "—"
                    ),
                    100 * retained.mean(),
                ]
            )
    table(
        "Arm Branch Dead-before-boundary Dead-before-revisit Dead-after-revisit Live-other Retained No-revisit Delay Retained%",
        rows,
    )
    print("## Read-only decisions at the currently controlled site\n")
    print(
        "Counts cover survivors only. Matched accuracy balances the commands and outcomes. Live-correct uses every assigned life. Coverage is the mean minimum command count. Free new choice refers to the physical new marker in either branch.\n"
    )
    rows = []
    for (a, t), r in scores.iterrows():
        accuracy = 100 * (r.minor + r.major) / 64
        rows.append(
            [
                a,
                t,
                int(r.n),
                accuracy / r.n,
                accuracy / (8 * N),
                *[
                    100 * r[key] / (32 * r.n)
                    for key in ["minor", "major", "stay", "leave", "new"]
                ],
                r.coverage / r.n,
            ]
        )
    table(
        "Arm Bout Living Matched% Live-correct% Minority% Majority% Stay-food% Leave-trap% Free-new% Coverage",
        rows,
    )
    print("## First-action interventions\n")
    print(
        "These protected diagnostic histories start the three futures on bout 33. F follows, X redirects, M redirects but suppresses the observation. Lifetime uses a 256-bout horizon. Conditional differences are descriptive.\n"
    )
    rows = []
    for name, part in [
        ("All", f),
        ("Would follow", f[f.d == 0]),
        ("Would redirect", f[f.d == 1]),
    ] + [(label, f[f.context == k]) for k, label in enumerate(CTX)]:
        if len(part):
            follow, explore, omit = part[["F", "X", "M"]].mean() * 100 / 256
            rows.append(
                [
                    name,
                    len(part),
                    100 * part.d.mean(),
                    follow,
                    explore,
                    omit,
                    explore - follow,
                    explore - omit,
                ]
            )
    table("States N Redirect% F X M X−F X−M", rows)
    print("## Complete paired estimates\n")
    print(
        "Direction, context, reserve and price rows give L minus Y. Flip percentages change the indicated input from low to high at identical diagnostic histories. Timing gain is the within-controller and within-context covariance of the redirect decision and X minus F. Retained evidence weights X minus M by that decision over all diagnostic states.\n"
    )
    table(
        "Measure Estimate Lower Upper", ([key, *values] for key, values in ci.items())
    )
    print(
        "Bootstrap PCG64 seed 142016. Linear percentile intervals. Supporting comparisons are pointwise."
    )


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Assertions required")
    OUT = Path(sys.argv[2]) if len(sys.argv) > 2 else Path.cwd()
    q = training()
    x, scores, unused = panels(q)
    ci, f = tests(x)
    report(x, scores, unused, q, ci, f)
