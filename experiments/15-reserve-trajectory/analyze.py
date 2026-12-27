"""Verify Stage 15 archives and compute paired whole-controller intervals."""

import sys
from pathlib import Path
import pandas as pd
import numpy as np

BASE = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent / "data"
ARMS = ["T", "Y", "G", "B", "L", "R", "S", "N", "T64", "B64", "L64", "N64"]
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
    q = read("tables", float_precision="round_trip")
    assert len(a) == N * 4 and len(q) == 128 * 4 * 3 * 144
    require(a.root.values.reshape(-1, 4) == np.arange(300000, 332768)[:, None])
    require(a.arm.values.reshape(-1, 4) == ["T", "B", "L", "N"])
    for col in ["old", "polarity", "context", "boundary"]:
        x = a[col].values.reshape(-1, 4)
        require(x == x[:, 0:1])
    a["controller"] = (a.root - 300000) // 256
    require(a.groupby(["controller", "arm", "old", "polarity", "context"]).size() == 8)
    require(q.state.between(0, 143))
    assert not q.duplicated(["controller", "arm", "epoch", "state"]).any()
    require(q.loc[q.epoch == 0, ["n0", "n1", "q0", "q1", "occupancy"]] == 0)
    require(q.loc[q.state % 3 == 0, "n1"] == 0)
    require(q.loc[q.n0 == 0, "q0"] == 0)
    require(q.loc[q.n1 == 0, "q1"] == 0)
    for epoch in [64, 256]:
        expected = (
            a[(a.root - 300000) % 256 < epoch]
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

    def early(times):
        t = n = 0
        for gap in times.split(".", 12)[:12]:
            if not gap:
                break
            t += int(gap, 16)
            if t > 12:
                break
            n += 1
        return n

    l["early"] = slots.times.map(early)
    count = slots.times.str.count(r"\.")
    require(count == l.tokens)
    # A late burst can exhaust all tokens without redirecting from the start.
    l["immediate"] = (
        l.redirect == np.minimum(64, l.bouts)
    ) & slots.times.str.fullmatch(r"(?:1\.)+")
    for idx in [0, 1, 2, 3, 4, 5, 7, 8, 9, 10, 11]:
        selected = l.arm == ARMS[idx]
        times = slots.times[selected]
        assert (times.str.count(r"\.") == l.redirect[selected]).all()
    # Compare every realized yoke to the donor prefix, including donor or recipient death.
    key = ["root", "context"]
    donor = slots[slots.arm == "T"].set_index(key).times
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
    initial = init[["new", "minor", "major", "coverage", "stay", "leave"]].sum()
    initial["n"] = len(init)
    groups = [
        pd.DataFrame(
            [initial], index=pd.MultiIndex.from_tuples([("A", 0)], names=["arm", "t"])
        )
    ]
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
        print("Auditing lives", start, file=sys.stderr, flush=True)
        name = f"{start:03}"
        l = read("lives-" + name)
        assert len(l) == 8192 * 8 * 12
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
        l["controller"] = (l.root - 340000) // 256
        for epoch in [64, 256]:
            actual = (
                q[q.controller.between(start, start + 31) & (q.epoch == epoch)]
                .groupby(["controller", "arm"])
                .occupancy.sum()
            )
            expected = (
                l[
                    l.arm.isin(
                        ["T", "B", "L", "N"]
                        if epoch == 256
                        else ["T64", "B64", "L64", "N64"]
                    )
                ]
                .groupby(["controller", "arm"])
                .bouts.sum()
            )
            require(actual.values == expected.values)
        l.arm = pd.Categorical(l.arm, ARMS, ordered=True)
        l = l.sort_values(["root", "context", "arm"])

        def shape(key):
            return l[key].values.reshape(8192, 8, 12)

        require(
            shape("root")
            == np.arange(340000 + 256 * start, 340000 + 256 * (start + 32))[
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


def secondary(x, scores, unused, q):
    print("## Lifetime and energy per assigned life\n")
    print(
        "T uses reserve history, Y exchanges T schedules, G follows, B uses matched error, L uses the original encoding, N adds back the surcharge, R redirects in random slots, S balances scheduled sites. The 64 suffix denotes a frozen intermediate table. G also represents epoch zero. Area is the reserve sum divided by the full horizon. Quote includes all attempted base charges and surcharges. Loss is the magnitude clipped below zero at settlement.\n"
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
        "Eligible counts include every live decision with a token. Both-sampled, unseen and tie shares condition on eligibility. State counts include exhausted states. Always-redirect counts lives redirecting from bout one through exhaustion or earlier death.\n"
    )
    rows = []
    for i in [0, 3, 4, 7, 8, 9, 10, 11]:
        a = ARMS[i]
        z = q[(q.arm == a[0]) & (q.epoch == (64 if a.endswith("64") else 256))]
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
                accuracy / (N if t == 0 else 8 * N),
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
    print("## Early costs and censoring\n")
    print(
        "Early covers attempts 1–12. Unused is the mean number of unspent tokens at termination. Death before a checkpoint excludes death on that decision.\n"
    )
    table(
        "Arm Early-slots Early-deaths Unused Dead-before-b+12 Dead-before-b+48",
        (
            [
                arm,
                x["early"][:, :, i].sum(),
                (x["bouts"][:, :, i] <= 12).sum(),
                64 - x["tokens"][:, :, i].mean(),
                *(
                    (x["bouts"][:, :, i] < x["boundary"][:, :, i] + j).sum()
                    for j in (12, 48)
                ),
            ]
            for i, arm in enumerate(ARMS)
        ),
    )


KEY = ["root", "context", "offset"]
PAIRS = [(0, 1), (0, 2), (1, 2)]
LABEL = ["Decline", "Stable", "Recovery"]


def windows(x, start):
    f = read(f"forks-{start:03}")
    ix = f.root.values - 340000, f.context.values, 0
    f["old"] = x["old"][ix]
    f["boundary"] = x["boundary"][ix]
    f["decision"] = f.boundary + f.offset
    f["panel"] = (f.root - 340000) // 256
    f["price"] = 4 * (f.context % 2)
    f["branch"] = np.where(f.context < 4, "Reversal", "Sham")
    f["code"] = f.state // 3 % 3
    f["exposure"] = (f.visits >= 8).astype(int)
    f["budget"] = f.state % 3
    require(
        f.reason
        == np.where(x["bouts"][ix] < f.decision, 1, np.where(f.tokens == 0, 2, 0))
    )
    require(f.tokens.between(0, 64))
    # Decode T schedules independently of the eligibility and fork records.
    slots = read(f"slots-{start:03}", keep_default_na=False)
    slots = slots[slots.arm == "T"]
    require(
        f[["root", "context"]].values
        == slots[["root", "context"]].values.repeat(2, axis=0)
    )
    from itertools import accumulate

    for schedule, ts, remaining, actions in zip(
        slots.times,
        f.decision.values.reshape(-1, 2),
        f.tokens.values.reshape(-1, 2),
        f.d.values.reshape(-1, 2),
        strict=True,
    ):
        times = list(accumulate(int(gap, 16) for gap in schedule.split(".")[:-1]))
        for t, n, d in zip(ts, remaining, actions):
            assert n == 64 - sum(bout < t for bout in times)
            assert d == int(t in times)
    del slots
    live = f.reason != 1
    require(f.energy.between(1, 256) == live)
    require(
        f.loc[live, "budget"]
        == np.where(f.tokens[live] == 0, 0, np.where(f.tokens[live] <= 16, 1, 2))
    )
    energy = np.searchsorted([32, 64, 128], f.energy)
    require(
        f.state[live]
        == (
            (((energy * 2 + f.price // 4) * 2 + f.exposure) * 3 + f.code) * 3 + f.budget
        )[live]
    )
    ok = f.reason == 0
    require(f.post_X == f.post_M)
    require(f.loc[~ok, ["d", "F", "X", "M", "post_F", "post_X"]] == 0)
    for a in ["F", "X", "M"]:
        require(f.loc[ok, a].between(1, 256))
        require((f.loc[ok, a] == 1) == (f.loc[ok, "post_" + a] == 0))
    # The chosen arm must replay the next 256 attempts of the actual life exactly.
    require(
        np.where(f.d == 1, f.X, f.F)[ok]
        == np.minimum(256, x["bouts"][ix] - f.decision + 1)[ok]
    )
    a = f[ok]
    l = read(f"ledger-{start:03}")

    def w(key):
        return l[key].values.reshape(-1, 12)

    for key in KEY:
        require(w(key) == a[key].values[:, None])
    require(w("t") == a.decision.values[:, None] - np.arange(12, 0, -1))
    require(l.base == 2)
    require(l.fee == l.redirect * 4 * (l.context % 2))
    require(l.pay == np.where(l.good > l.bad, l.payout, 0))
    require(l.payout.abs() == 12)
    raw = l.before - l.base - l.fee + l.pay
    require(l.spill == np.maximum(raw - 256, 0))
    require(l.after == raw - l.spill)
    require(w("before")[:, 1:] == w("after")[:, :-1])
    require(w("after")[:, -1] == a.energy)
    require(w("controlled") == np.where(a.context < 4, 1 - a.old, a.old)[:, None])
    e = np.column_stack([w("before"), w("after")[:, -1]])
    delta = e[:, -1] - e[:, 0]

    def code(d):
        return np.where(d <= -12, 0, np.where(d >= 12, 2, 1))

    require(code(delta) == a.code)
    ordinary = 1 - w("redirect")
    count = ordinary.sum(1)
    ordinary_correct = (ordinary * (w("marker") == w("controlled"))).sum(1)
    error = (
        ((w("payout") > 0) - (w("good") + 1) / (w("good") + w("bad") + 2)) ** 2
    ).mean(1)
    for name, value in dict(
        delta=delta,
        adjusted=code(delta + w("fee").sum(1)),
        cap=e.max(1) == 256,
        span=np.ptp(e, axis=1),
        movement=abs(np.diff(e, axis=1)).sum(1),
        first6=e[:, 6] - e[:, 0],
        last6=e[:, -1] - e[:, 6],
        ordinary=count,
        at_site=ordinary_correct / np.where(count > 0, count, np.nan),
        error=error,
        controlled=w("controlled")[:, 0],
        **{k: w(k).sum(1) for k in ["base", "fee", "pay", "spill", "redirect"]},
    ).items():
        f.loc[ok, name] = np.asarray(value, dtype=float)
    require(
        f.loc[ok & (f.price == 0), "adjusted"] == f.loc[ok & (f.price == 0), "code"]
    )
    return f


def lookup(q):
    return q[(q.arm == "T") & (q.epoch == 256)].sort_values(["controller", "state"])


def flips(z, rows):
    ix = np.asarray(rows)
    gap = (z.q1 - z.q0).values[ix]
    n0, n1 = z.n0.values[ix], z.n1.values[ix]
    a = (gap > 0).astype(int)
    return (
        gap,
        a,
        [
            [
                LABEL[i],
                len(ix),
                100 * a[:, i].mean(),
                (gap[:, i] == 0).sum(),
                ((n0[:, i] + n1[:, i]) == 0).sum(),
                ((n0[:, i] > 0) & (n1[:, i] > 0)).sum(),
            ]
            for i in range(3)
        ],
    )


def pair_row(gap, a, i, j, mask):
    change = (a[:, j] - a[:, i])[mask]
    return [
        LABEL[i] + "→" + LABEL[j],
        len(change),
        100 * (change != 0).mean(),
        100 * (change > 0).mean(),
        100 * (change < 0).mean(),
        (gap[:, j] - gap[:, i])[mask].mean(),
    ]


def constructed(z):
    import itertools

    rows = []
    paths = []
    for panel, e, p, v, t in itertools.product(
        range(128), [64, 192], [0, 4], [0, 8], [64, 8]
    ):
        triplet = []
        for code, blocks in enumerate([[2, 1, 0, 1], [1, 1, 1, 1], [0, 1, 2, 1]]):
            history = [e]
            for n in blocks:
                for step in range(1, 7):
                    history.append(
                        history[-1]
                        + (
                            10
                            if (step == 3 and n > 0) or (step == 5 and n == 2)
                            else -2
                        )
                    )
            assert min(history) > 0 and max(history) < 256 and history[-1] == e
            assert history[-1] - history[12] == 12 * (code - 1)
            state = (
                (
                    ((np.searchsorted([32, 64, 128], e) * 2 + p // 4) * 2 + v // 8) * 3
                    + code
                )
                * 3
                + 1
                + int(t > 16)
            )
            triplet.append(panel * 144 + state)
            paths.append([panel, e, p, v, t, code, state])
        rows.append(triplet)
    gap, a, sampling = flips(z, rows)
    out = pd.DataFrame(
        paths, columns="panel energy price visits tokens code state".split()
    )
    out["gap"] = gap.ravel()
    out["redirect"] = a.ravel()
    out.to_csv(OUT / "constructed.csv", index=False)
    print("## Equal-reserve lookups\n")
    print(
        "Constructed paths end at 64 or 192. Each triplet holds price, alternative exposure and tokens fixed. The Q column is the change in redirect minus follow value. A tie follows.\n"
    )
    table("Code Lookups Redirect% Ties Unseen Both-sampled", sampling)
    table(
        "Constructed N Disagree% Follow→redirect% Redirect→follow% ΔQ",
        [pair_row(gap, a, i, j, slice(None)) for i, j in PAIRS],
    )


def natural(x, q):
    f = pd.concat([windows(x, start) for start in range(0, 128, 32)], ignore_index=True)
    f.sort_values(KEY, inplace=True, ignore_index=True)
    assert len(f) == 524288
    require(f.root.values.reshape(-1, 16) == np.arange(340000, 372768)[:, None])
    require(f.context.values.reshape(-1, 16) == np.arange(8).repeat(2))
    require(f.offset.values.reshape(-1, 2) == [12, 48])
    f["D"] = (f.X - f.F) * 100 / 256
    f["net"] = f.d * f.D
    f["memory"] = f.d * (f.X - f.M) * 100 / 256
    a = f[f.reason == 0].copy()
    rows = (a.panel * 144 + a.state - a.code * 3).values[:, None] + np.arange(3) * 3
    gap, actions, sampling = flips(lookup(q), rows)
    require(actions[np.arange(len(a)), a.code.values] == a.d)
    print(
        "Natural snapshots use all three read-only lookups on every eligible T state. The support test below further requires both codes to occur in a matching group.\n"
    )
    table("Code Lookups Redirect% Ties Unseen Both-sampled", sampling)
    table(
        "Natural N Disagree% Follow→redirect% Redirect→follow% ΔQ",
        [pair_row(gap, actions, i, j, slice(None)) for i, j in PAIRS],
    )
    return f, a, gap, actions


def match(f, a, gap, actions, metrics):
    ratios = {}
    details = []
    support = []
    pair_info = {}
    diag = a[
        KEY
        + [
            "panel",
            "old",
            "energy",
            "tokens",
            "exposure",
            "budget",
            "code",
            "d",
            "D",
            "net",
            "memory",
            "cap",
            "delta",
            "adjusted",
            "span",
            "movement",
            "first6",
            "last6",
            "error",
            "at_site",
        ]
    ].copy()
    for i in range(3):
        diag[f"action{i}"] = actions[:, i]
        diag[f"gap{i}"] = gap[:, i]
    for name, subset, den in [
        ("Primary", a, 4096),
        ("Exact tokens", a, 4096),
        ("No cap", a[a.cap == 0], 4096),
        ("A→B", a[a.old == 0], 2048),
        ("B→A", a[a.old == 1], 2048),
    ]:
        keys = [
            "panel",
            "context",
            "offset",
            "energy",
            "exposure",
            "tokens" if name == "Exact tokens" else "budget",
        ]
        groups = subset.groupby(keys, sort=False)
        p = groups.d.transform("mean")
        gain = (subset.d - p) * subset.D
        overlap = groups.code.transform("nunique") > 1
        mixed = (p > 0) & (p < 1)
        assert abs((subset.d - p).sum()) < 1e-7
        require(gain[~mixed] == 0)
        if name == "Primary":
            f["gain"] = 0.0
            f.loc[subset.index, "gain"] = gain
            diag["p"] = p
        diag[name + "_gain"] = gain

        def totals(values):
            return (
                values.groupby(subset.panel)
                .sum()
                .reindex(range(128), fill_value=0)
                .values
            )

        metrics[name] = totals(gain) / den
        details.append(
            [
                name,
                len(subset),
                overlap.sum(),
                mixed.sum(),
                gain.sum() / (128 * den),
                gain[overlap].mean(),
                gain[mixed].mean(),
            ]
        )
        present = [
            (subset.code == i)
            .groupby([subset[k] for k in keys], sort=False)
            .transform("any")
            for i in range(3)
        ]
        for i, j in PAIRS:
            ok = present[i] & present[j] & subset.code.isin([i, j])
            count = totals(ok)
            pct = 100 * ok.sum() / (128 * den)
            n = (count > 0).sum()
            label = LABEL[i] + "→" + LABEL[j]
            support.append([name, label, ok.sum(), pct, n])
            if name == "Primary":
                diag["support" + str(i) + str(j)] = ok.astype(int)
                num = totals(ok & (actions[:, i] != actions[:, j]))
                ratios[label] = (100 * num, count, pct >= 1 and n >= 64)
                pair_info[label] = pair_row(gap, actions, i, j, ok)
    metrics["Direction gap"] = metrics["A→B"] - metrics["B→A"]
    diag.to_csv(
        OUT / "matching.csv.gz", index=False, compression={"method": "gzip", "mtime": 0}
    )
    print("## Overlap and sensitivity\n")
    print(
        "Overlap requires multiple observed codes at identical current reserve and other matched coordinates. Mixed requires different actions. Only the first gain column includes every assigned position. Directional denominators are 262,144 each. Other denominators are 524,288.\n"
    )
    table("Grouping Eligible Overlap Mixed Gain On-overlap On-mixed", details)
    table("Grouping Pair Supported Share% Panels", support)
    table(
        "Primary-pair N Disagree% Follow→redirect% Redirect→follow% ΔQ",
        pair_info.values(),
    )
    return ratios


def effects(x, f, metrics):
    for i, arm in enumerate(ARMS):
        metrics["Lifetime " + arm] = means(x["v"][:, :, i])
        if i:
            metrics["T minus " + arm] = means(x["v"][:, :, 0] - x["v"][:, :, i])
    for label, sl in [("Reversal", slice(4)), ("Sham", slice(4, 8))]:
        for j in [2, 3, 4, 5, 6, 7]:
            metrics[label + " T minus " + ARMS[j]] = means(
                x["v"][:, sl, 0] - x["v"][:, sl, j]
            )
    switch = x["switch"][:, :4] - x["switch"][:, 4:]
    metrics["Retained T minus R"] = means(switch[:, :, 0] - switch[:, :, 5])
    rows = []
    for name, part in [
        ("All", f),
        ("Reversal", f[f.context < 4]),
        ("Sham", f[f.context >= 4]),
        ("b+12", f[f.offset == 12]),
        ("b+48", f[f.offset == 48]),
    ] + [(f"{b} b+{t}", p) for (b, t), p in f.groupby(["branch", "offset"])]:
        good = part[part.reason == 0]
        rows.append(
            [
                name,
                len(part),
                *((part.reason == r).sum() for r in (1, 2, 3, 0)),
                100 * len(good) / len(part),
                100 * good.d.mean(),
                *(good[c].mean() * 100 / 256 for c in ["F", "X", "M"]),
            ]
        )
        for key in ["gain", "net", "memory"]:
            metrics[f"{name} {key}"] = part.groupby("panel")[key].mean().values
    require(np.allclose(metrics["Primary"], metrics["All gain"]))
    print("## Decision opportunities\n")
    print(
        "The last four percentages condition on eligibility. F follows, X redirects and M suppresses only the first evidence update after the same redirect. Timing, net and memory intervals below include every assignment.\n"
    )
    table(
        "Group Assigned Dead Exhausted Incomplete Eligible Eligible% Redirect% F% X% M%",
        rows,
    )


def environment(f, a):
    print("## Natural windows\n")
    print(
        "Each row below uses all assigned positions for that branch. The final column is conditional on eligibility.\n"
    )
    table(
        "Branch Assigned Eligible Decline% Stable% Recovery% Decline-if-eligible%",
        (
            [
                name,
                len(g),
                (g.reason == 0).sum(),
                *[100 * ((g.reason == 0) & (g.code == i)).mean() for i in range(3)],
                100 * (g.loc[g.reason == 0, "code"] == 0).mean(),
            ]
            for name, g in f.groupby("branch")
        ),
    )
    print(
        "First table counts all assigned positions. The second table averages eligible 12-bout windows. Controlled is the fraction of ordinary choices at the controlled marker among windows with an ordinary probe. Error is the reconstructed pre-feedback squared error. Cap includes the starting point.\n"
    )
    counts = []
    stats = []
    by = ["branch", "price", "offset"]
    for (b, p, t), g in f.groupby(by):
        ok = g[g.reason == 0]
        counts.append(
            [
                b,
                p,
                t,
                len(g),
                *((g.reason == r).sum() for r in (1, 2, 3)),
                *((ok.code == i).sum() for i in range(3)),
            ]
        )
        stats.append(
            [
                b,
                p,
                t,
                *[
                    ok[k].mean()
                    for k in [
                        "base",
                        "fee",
                        "pay",
                        "spill",
                        "redirect",
                        "delta",
                        "span",
                        "movement",
                        "first6",
                        "last6",
                    ]
                ],
                100 * ok.cap.mean(),
                100 * (ok.ordinary > 0).mean(),
                100 * ok.at_site.mean(),
                ok.error.mean(),
            ]
        )
    table(
        "Branch Price Offset Assigned Dead Exhausted Incomplete Decline Stable Recovery",
        counts,
    )
    table(
        "Branch Price Offset Base Fee Pay Spill Redirects Δ Range Movement Δ1 Δ2 Cap% Ordinary% Controlled% Error",
        stats,
    )
    print(
        "Identical T paths with the paid surcharge added back. The independently trained N policy also changes the paths it samples.\n"
    )
    table(
        "Price T-code Adjusted-decline Adjusted-stable Adjusted-recovery",
        (
            [p, LABEL[c], *((g.adjusted == i).sum() for i in range(3))]
            for (p, c), g in a.groupby(["price", "code"])
        ),
    )
    stable = a[a.code == 1]
    table(
        "Stable N Cap% Mean-range Mean-movement",
        (
            [name, len(z), 100 * z.cap.mean(), z.span.mean(), z.movement.mean()]
            for name, z in [
                ("Opposing halves", stable[stable.first6 * stable.last6 < 0]),
                ("Other", stable[stable.first6 * stable.last6 >= 0]),
            ]
        ),
    )
    a.groupby(by + ["code", "controlled"]).agg(
        n=("d", "size"),
        redirect_rate=("d", "mean"),
        pay=("pay", "mean"),
        fee=("fee", "mean"),
        spill=("spill", "mean"),
        ordinary=("ordinary", "mean"),
        at_site=("at_site", "mean"),
        error=("error", "mean"),
        cap=("cap", "mean"),
    ).to_csv(OUT / "windows.csv")


def intervals(metrics, ratios):
    rng = np.random.Generator(np.random.PCG64(152016))
    draws = rng.integers(128, size=(10000, 128))
    w = np.array([np.bincount(row, minlength=128) for row in draws])

    def bounds(sample):
        return np.percentile(sample, [2.5, 97.5], axis=0, method="linear")

    matrix = np.column_stack(list(metrics.values()))
    ci = dict(zip(metrics, zip(matrix.mean(0), *bounds((w / 128) @ matrix))))
    panels = pd.DataFrame(metrics)
    gate = []

    def check(rank, key, minimum, eq=False, supported=True):
        value, lo, hi = ci[key]
        if not supported:
            result = "Insufficient overlap"
        elif eq:
            result = (
                "Pass"
                if lo > -minimum and hi < minimum
                else ("Miss" if lo >= minimum or hi <= -minimum else "Inconclusive")
            )
        else:
            result = (
                "Pass"
                if lo > minimum
                else ("Miss" if hi <= minimum else "Inconclusive")
            )
        gate.append(
            [rank, key, ("±" if eq else ">") + str(minimum), value, lo, hi, result]
        )

    check(1, "Primary", 0)
    for key, (num, den, supported) in ratios.items():
        panels[key + " count"] = den
        panels[key + " disagreements"] = num // 100
        n = w @ den
        ci[key] = (
            (num.sum() / den.sum(), *bounds((w @ num) / n))
            if np.all(n)
            else (np.nan,) * 3
        )
        check(2, key, 5, supported=supported and np.all(n))
    for key in ["All net", "All memory"]:
        check(3, key, 0)
    for a, m in zip("BLGRS", [2, 2, 0, -2, -2]):
        check(4, "T minus " + a, m)
    for key in ["A→B", "B→A"]:
        check(5, key, 0)
    check(5, "Direction gap", 5, eq=True)
    for branch in ["Reversal", "Sham"]:
        check(5, branch + " T minus L", -2)
    check(5, "Retained T minus R", -5)
    panels.to_csv(OUT / "panels.csv", index_label="panel")
    pd.DataFrame.from_dict(
        ci, orient="index", columns=["estimate", "lower", "upper"]
    ).to_csv(OUT / "intervals.csv", index_label="measure")
    print("## Ordered checks\n")
    print(
        "All later checks are exploratory after the first failed or inconclusive row. Pair rows measure disagreement as a percentage of supported snapshots. Timing, net and memory use 256 bouts. Whole-life differences use 4,096. Retained switching uses reversal minus sham.\n"
    )
    table("Order Measure Margin Estimate Lower Upper Check", gate)
    print(
        "Primary timing gain in bouts with 95%% interval **%.4f [%.4f, %.4f]**.\n"
        % tuple(v * 2.56 for v in ci["Primary"])
    )
    print("## Paired estimates\n")
    table(
        "Measure Estimate Lower Upper", ([name, *values] for name, values in ci.items())
    )


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Assertions required")
    OUT = Path(sys.argv[2]) if len(sys.argv) > 2 else Path.cwd()
    q = training()
    x, scores, unused = panels(q)
    print("# Stage 15 · Does reserve history improve exploration timing?\n")
    print(
        "[Interpretation and reproduction](NOTES.md) · [Approved design](DESIGN.md) · [Intervals](intervals.csv) · [Panel estimates](panels.csv) · [Windows](windows.csv) · [Survival](survival.csv)\n"
    )
    print(
        "128 independent panels, 32,768 held-out roots and eight contexts per root. Every arm retains 262,144 lives. T contributes 524,288 scheduled decisions including deaths. Paired 95% pointwise intervals use 10,000 whole-panel resamples with PCG64 seed 152016 and linear percentiles. Differences are percentage points.\n"
    )
    constructed(lookup(q))
    f, a, gap, actions = natural(x, q)
    metrics = {}
    ratios = match(f, a, gap, actions, metrics)
    effects(x, f, metrics)
    intervals(metrics, ratios)
    environment(f, a)
    secondary(x, scores, unused, q)
    print(
        "All tables use the approved allocation. See [full-precision estimates](intervals.csv) for decisions near a threshold."
    )
