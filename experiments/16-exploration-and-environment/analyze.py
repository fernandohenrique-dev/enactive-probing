"""Verify Stage 16 archives and compute paired whole-controller intervals."""

import sys
from pathlib import Path
import pandas as pd
import numpy as np

BASE = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent / "data"
LEARN = ["A", "P", "C", "T", "N"]
ARMS = LEARN + ["Api", "A0", "G", "R", "S"] + [a + "64" for a in LEARN]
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
    assert len(a) == N * 5 and len(q) == 128 * 17 * 144
    require(a.root.values.reshape(-1, 5) == np.arange(400000, 432768)[:, None])
    require(a.arm.values.reshape(-1, 5) == LEARN)
    for col in ["old", "polarity", "context", "boundary"]:
        x = a[col].values.reshape(-1, 5)
        require(x == x[:, 0:1])
    a["controller"] = (a.root - 400000) // 256
    require(a.groupby(["controller", "arm", "old", "polarity", "context"]).size() == 8)
    require(q.state.between(0, 143))
    assert not q.duplicated(["controller", "arm", "epoch", "state"]).any()
    require(q.loc[q.epoch == 0, ["n0", "n1", "q0", "q1", "occupancy"]] == 0)
    require(q.loc[q.state % 3 == 0, "n1"] == 0)
    require(q.loc[q.n0 == 0, "q0"] == 0)
    require(q.loc[q.n1 == 0, "q1"] == 0)
    for epoch in [64, 256]:
        expected = (
            a[(a.root - 400000) % 256 < epoch]
            .groupby(["controller", "arm"])[["bouts", "slots"]]
            .sum()
        )
        got = (
            q[(q.epoch == epoch) & q.arm.isin(LEARN)]
            .groupby(["controller", "arm"])[["n0", "n1"]]
            .sum()
        )
        require(expected.bouts == got.n0 + got.n1)
        require(expected.slots == got.n1)

    def weights(a):
        return (
            q[(q.arm == a) & (q.epoch == 256)]
            .sort_values(["controller", "state"])[["q0", "q1", "n0", "n1"]]
            .values
        )

    for arm in ["A0", "Api"]:
        require(weights(arm) == weights("A"))
    return q


def audit_slots(l, slots):
    require(
        l[["root", "context", "arm"]].values == slots[["root", "context", "arm"]].values
    )

    from itertools import accumulate
    from bisect import bisect_left

    def counts():
        for text, b, h in zip(slots.times, l.boundary, l.bouts):
            times = list(accumulate(int(v, 16) for v in text.split(".")[:-1]))
            assert not times or times[-1] <= h
            yield (
                bisect_left(times, 13),
                *(bisect_left(times, b + j) for j in [0, 12, 48]),
            )

    a = np.fromiter(counts(), dtype=np.dtype((np.int16, (4,))), count=len(l))
    for j, col in enumerate(["early", "before", "at12", "at48"]):
        l[col] = a[:, j]
    count = slots.times.str.count(r"\.")
    require(count == l.tokens)
    # A late burst can exhaust all tokens without redirecting from the start.
    l["immediate"] = (
        l.redirect == np.minimum(64, l.bouts)
    ) & slots.times.str.fullmatch(r"(?:1\.)+")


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
            [initial], index=pd.MultiIndex.from_tuples([("pre", 0)], names=["arm", "t"])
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
    reasons = []
    for start in range(0, 128, 32):
        print("Auditing lives", start, file=sys.stderr, flush=True)
        name = f"{start:03}"
        l = read("lives-" + name)
        assert len(l) == 8192 * 8 * len(ARMS)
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
        audit_slots(l, read("slots-" + name, keep_default_na=False))
        r = read("reasons-" + name)
        z = l[l.arm.isin(["A", "P", "C", "A64", "P64", "C64", "A0", "Api"])]
        require(
            z[["root", "context", "arm"]].values == r[["root", "context", "arm"]].values
        )
        require(r.iloc[:, 3:].sum(axis=1).values == z.bouts.values)
        reasons.append(r.groupby("arm")[list(r.columns[3:])].sum())
        del z, r
        score.append(audit_scores(l, read("scores-" + name)))
        # Curves count all deaths through each bout, including fatal last bouts.
        deaths = l[l.death > 0].groupby(["arm", "context", "bouts"]).size()
        curves.append(deaths)
        l["controller"] = (l.root - 440000) // 256
        for epoch in [64, 256]:
            actual = (
                q[q.controller.between(start, start + 31) & (q.epoch == epoch)]
                .groupby(["controller", "arm"])
                .occupancy.sum()
            )
            expected = (
                l[l.arm.isin(ARMS[:7] if epoch == 256 else ARMS[10:])]
                .groupby(["controller", "arm"])
                .bouts.sum()
            )
            require(actual.values == expected.values)
        l.arm = pd.Categorical(l.arm, ARMS, ordered=True)
        l = l.sort_values(["root", "context", "arm"])

        def shape(key):
            return l[key].values.reshape(8192, 8, len(ARMS))

        require(
            shape("root")
            == np.arange(440000 + 256 * start, 440000 + 256 * (start + 32))[
                :, None, None
            ]
        )
        for key in ["old", "polarity", "boundary"]:
            require(shape(key) == shape(key)[:, :1, :1])
        cell = 2 * shape("old")[:, 0, 0] + shape("polarity")[:, 0, 0]
        for x in range(4):
            require((cell.reshape(32, 256) == x).sum(1) == 64)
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
    return (
        x,
        pd.concat(score).groupby(level=[0, 1]).sum(),
        pd.concat(reasons).groupby(level=0).sum(),
    )


def means(a):
    return a.reshape(128, -1).mean(axis=1)


def secondary(x, scores, reasons, q):
    print("## Lifetime and energy per assigned life\n")
    print(
        "A uses action–return pairing, P shuffles it, Api and A0 use A with shuffled and neutral inputs respectively, C uses fees, T uses reserve change, N adds back the surcharge, G follows, R redirects in random slots, S balances scheduled sites. The 64 suffix denotes a frozen intermediate table. G also represents epoch zero. Area is the reserve sum divided by the full horizon. Quote includes all attempted base charges and surcharges. Loss is the magnitude clipped below zero at settlement.\n"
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
    print("## History inputs across live attempts\n")
    print(
        "For A, P and Api, low and high indicate lower and higher redirect returns. For C these count declines removed and retained after fee add-back. Other includes stable and recovering windows.\n"
    )
    table(
        "Arm Warm Other Unmixed Tie Low High Neutral",
        ([name, *r] for name, r in reasons.iterrows()),
    )
    print("## Learning and occupancy\n")
    print(
        "Eligible counts include every live decision with a token. Both-sampled, unseen and tie shares condition on eligibility. State counts include exhausted states. Always-redirect counts lives redirecting from bout one through exhaustion or earlier death.\n"
    )
    rows = []
    for i in [*range(7), *range(10, 15)]:
        a = ARMS[i]
        z = q[
            (q.arm == a.removesuffix("64"))
            & (q.epoch == (64 if a.endswith("64") else 256))
        ]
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


def windows(x, start):
    f = read(f"forks-{start:03}")
    ix = f.root.values - 440000, f.context.values, 0
    f["old"] = x["old"][ix]
    f["boundary"] = x["boundary"][ix]
    f["decision"] = f.boundary + f.offset
    f["panel"] = (f.root - 440000) // 256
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
    # Check A schedules independently of the eligibility and fork records.
    for offset, col in [(12, "at12"), (48, "at48")]:
        sel = f.offset == offset
        require(f.tokens[sel].values == 64 - x[col][ix][sel])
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
    a = f[live]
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

    red = w("redirect")
    y = w("pay")
    n = red.sum(1)
    total = y.sum(1)
    price = a.price.values

    def code(pay):
        margin = 12 * (red * pay).sum(1) - n * total - price * n * (12 - n)
        return np.where(delta <= -12, 1 + np.sign(margin), 1)

    require(code(y) == a.code)
    from functools import lru_cache
    from itertools import combinations

    @lru_cache(None)
    def distribution(pos, neg, count, p):
        # Enumerate index subsets, including the actual assignment. Equal
        # settlement values at distinct indices retain their multiplicities.
        outcomes = [12] * pos + [-12] * neg + [0] * (12 - pos - neg)
        counts = np.zeros(3)
        for subset in combinations(outcomes, count):
            diff = 12 * sum(subset) - count * sum(outcomes) - p * count * (12 - count)
            counts[1 + int(diff > 0) - int(diff < 0)] += 1
        return counts / counts.sum()

    probs = np.zeros((len(n), 3))
    probs[:, 1] = 1
    pos = (y > 0).sum(1)
    neg = (y < 0).sum(1)
    for j in np.flatnonzero((delta <= -12) & (n > 0) & (n < 12)):
        probs[j] = distribution(int(pos[j]), int(neg[j]), int(n[j]), int(price[j]))
    for col, values in dict(
        delta=delta,
        cap=e.max(1) == 256,
        n=n,
        total=total,
        mask=red @ (1 << np.arange(12)),
        rotate=code(np.roll(y, 6, axis=1)),
        p0=probs[:, 0],
        p1=probs[:, 1],
        p2=probs[:, 2],
    ).items():
        f.loc[live, col] = values
    return f


def diagnostics(x, tables):
    f = pd.concat(
        [windows(x, i) for i in range(0, 128, 32)], ignore_index=True
    ).sort_values(KEY, ignore_index=True)
    assert len(f) == 524288
    require(f.root.values.reshape(-1, 16) == np.arange(440000, 472768)[:, None])
    require(f.context.values.reshape(-1, 16) == np.arange(8).repeat(2))
    require(f.offset.values.reshape(-1, 2) == [12, 48])
    q = tables[(tables.arm == "A") & (tables.epoch == 256)].sort_values(
        ["controller", "state"]
    )
    eligible = f.reason == 0
    z = f[eligible]
    rows = (z.panel * 144 + z.state - 3 * z.code).values[:, None] + 3 * np.arange(3)
    gap = (q.q1 - q.q0).values[rows]
    acts = (gap > 0).astype(int)
    require(acts[np.arange(len(z)), z.code] == z.d)
    for i in range(3):
        f.loc[eligible, f"a{i}"] = acts[:, i]
        f.loc[eligible, f"gap{i}"] = gap[:, i]
        for key in ["n0", "n1"]:
            f.loc[eligible, f"{key}_{i}"] = q[key].values[rows[:, i]]
    f["sampled"] = (f[["n0_0", "n1_0", "n0_2", "n1_2"]] > 0).all(axis=1)
    f["mixed"] = eligible & (f.delta <= -12) & f.n.between(1, 11)
    f["q"] = 0.0
    f.loc[eligible, "q"] = (acts * z[["p0", "p1", "p2"]].values).sum(1)
    f["rot"] = 0
    f.loc[eligible, "rot"] = acts[np.arange(len(z)), z.rotate.astype(int)]
    f["D"] = (f.X - f.F) * 100 / 256
    f["I"] = (f.X - f.M) * 100 / 256
    f["rate"] = 100 * (f.d - f.q)
    f["gain"] = (f.d - f.q) * f.D
    f["rotation"] = (f.d - f.rot) * f.D
    f["net"] = f.d * f.D
    f["memory"] = f.d * f.I
    f["flip"] = (f.a0 != f.a2) & eligible
    for label, key, sel, control in [
        ("center", "budget", f.mixed, "q"),
        ("exact", "tokens", f.mixed, "q"),
        ("nocap", "budget", f.mixed & (f.cap == 0), "q"),
        ("rot_center", "budget", f.mixed, "rot"),
    ]:
        g = f[sel].copy()
        g["contrast"] = g.d - g[control]
        grouping = g.groupby(
            ["panel", "context", "offset", "energy", "exposure", key], sort=False
        ).contrast
        varying = grouping.transform("max") - grouping.transform("min") > 1e-12
        centered = g.contrast - grouping.transform("mean")
        require(abs(centered.sum()) < 1e-7)
        f[label] = 0.0
        f.loc[sel, label] = (centered * g.D).where(varying, 0.0)
        f[label + "_support"] = False
        f.loc[sel, label + "_support"] = varying
    f.to_csv(
        OUT / "decisions.csv.gz",
        index=False,
        compression={"method": "gzip", "mtime": 0},
    )
    return f


def factorial(x, f):
    columns = ["R1", "R0", "RW", "S1", "S0", "SW"]
    c = pd.concat(
        [read(f"copies-{i:03}") for i in range(0, 128, 32)], ignore_index=True
    )
    require(c.root.values.reshape(-1, 8) == np.arange(440000, 472768)[:, None])
    require(c.context.values.reshape(-1, 8) == np.arange(4).repeat(2))
    require(c.donor.values.reshape(-1, 8) == [0, 1] * 4)
    assert len(c) == 262144
    ix = c.root.values - 440000, (c.context + 4 * c.donor).values, 0
    c["panel"] = (c.root - 440000) // 256
    c["price"] = 4 * (c.context % 2)
    c["old"] = x["old"][ix]
    c["boundary"] = x["boundary"][ix]
    c["life"] = x["bouts"][ix]
    require(
        c.reason
        == np.where(c.life < c.boundary, 1, np.where(c.life < c.boundary + 12, 2, 0))
    )
    for name in ["energy", "tokens"]:
        require(c[name].values[::2] == c[name].values[1::2])
    valid = c.reason == 0
    for name in columns:
        get = lambda col: c[name + "_" + col]
        require(
            get("end")[valid]
            == (c.energy - get("debit") + get("pay") - get("spill") + get("loss"))[
                valid
            ]
        )
        require((get("end")[valid] == 0) == (get("death")[valid] != 0))
        require(get("bouts")[valid].between(1, 12))
        require((get("death")[valid] > 0) | (get("bouts")[valid] == 12))
        require(get("end")[~valid] == -1)
        if name.endswith("0"):
            require(get("tokens")[valid] == c.tokens[valid])
    rows = []
    for b in "RS":
        p, o, w = [c[b + k + "_end"] for k in "10W"]
        require(p <= w)
        require(p[c.price == 0] == w[c.price == 0])
        require(p[c["mask"] == 0] == o[c["mask"] == 0])
        paid_alive = valid & (p > 0)
        require(c[b + "1_pay"][paid_alive] == c[b + "W_pay"][paid_alive])
        require(c[b + "1_tokens"][paid_alive] == c[b + "W_tokens"][paid_alive])
        c[b + "_fee"] = w - p
        c[b + "_action"] = o - w
    c["env0"] = c.S0_end - c.R0_end
    c["envW"] = c.SW_end - c.RW_end
    c["env1"] = c.S1_end - c.R1_end
    c["interaction"] = c.env1 - c.env0
    require(c.S0_end - c.R1_end == c.env0 + c.R_action + c.R_fee)
    require(c.S0_end - c.R1_end == c.S_action + c.S_fee + c.env1)
    c["complete"] = valid & (c[["R1_end", "R0_end", "S1_end", "S0_end"]] > 0).all(
        axis=1
    )
    c["pattern"] = sum(
        (c[name + "_end"] - c.energy <= -12).astype(int) * (8 >> j)
        for j, name in enumerate(["R1", "R0", "S1", "S0"])
    )
    c.loc[~c.complete, "pattern"] = -1
    for donor, b in enumerate("RS"):
        g = c[c.donor == donor]
        z = f[(f.offset == 12) & (f.context // 4 == donor)]
        require(z.root.values == g.root.values)
        require(z.context.values % 4 == g.context.values)
        live = g.reason.values == 0
        require((z.reason.values != 1) == live)
        require(g[b + "1_end"].values[live] == z.energy.values[live])
        require(g["mask"].values[live] == z["mask"].values[live])
        require(g[b + "1_tokens"].values[live] == z.tokens.values[live])
        require(g.energy.values[live] == (z.energy - z.delta).values[live])
        counts = g.pattern.value_counts()
        rows.append(
            [
                b,
                (g.reason == 1).sum(),
                (g.reason == 2).sum(),
                ((g.reason == 0) & ~g.complete).sum(),
                g.complete.sum(),
                counts.get(10, 0),
                counts.get(12, 0),
            ]
        )
    print("## Controlled copies\n")
    print(
        "Each donor has 131,072 assigned prefixes. R supplies the primary reversal schedule. S supplies the separate sham sensitivity schedule. Death before b, death during the donor window and truncated copies are distinct.\n"
    )
    table("Donor Pre-dead Donor-truncated Copy-truncated Complete 1010 1100", rows)
    table(
        "Pattern Reversal-schedule Sham-schedule",
        (
            [
                format(i, "04b"),
                *((c.pattern.eq(i) & c.donor.eq(d)).sum() for d in [0, 1]),
            ]
            for i in range(16)
        ),
    )
    print(
        "Bits in order R1, R0, S1, S0 indicate a decline of at least 12. A schedule-dependent pattern (1010) can include direct fees. A mapping-dependent pattern (1100) persists under both schedules. Neither is a label supplied to the agent.\n"
    )
    fields = [
        "env0",
        "envW",
        "env1",
        "R_fee",
        "S_fee",
        "R_action",
        "S_action",
        "interaction",
    ]
    print(
        "Mean reserve lost on complete copies. Environment compares sham with reversal under ordinary, waived and paid probes. Fees compare waived with paid. Action compares ordinary with waived. Interaction is environment under paid probes minus environment under ordinary probes.\n"
    )
    table(
        "Donor Price N Environment-0 Environment-W Environment-1 Fee-R Fee-S Action-R Action-S Interaction",
        (
            [d, p, len(g), *g[fields].mean()]
            for (d, p), g in c[c.complete].groupby(["donor", "price"])
        ),
    )
    rows = []
    for (d, p), g in c[c.complete].groupby(["donor", "price"]):
        for b in "RS":
            paid, ordinary, waived = [g[b + j + "_end"] - g.energy for j in "10W"]
            decline = paid <= -12
            refund = paid + (g.tokens - g[b + "1_tokens"]) * p
            rows.append(
                [
                    d,
                    p,
                    b,
                    decline.sum(),
                    (decline & (waived > -12)).sum(),
                    (decline & (waived <= -12) & (ordinary > -12)).sum(),
                    (decline & (ordinary <= -12) & (waived <= -12)).sum(),
                    ((refund <= -12) != (waived <= -12)).sum(),
                    ((ordinary <= -12) & (waived > -12)).sum(),
                ]
            )
    table(
        "Donor Price Map Paid-declines Waiver-removes Suppression-only Neither Add-back-disagreement Waived-protection",
        rows,
    )
    survival = []
    for d, g in c[valid].groupby("donor"):
        for name in columns:
            survival.append(
                [
                    d,
                    name,
                    len(g),
                    100 * (g[name + "_end"] > 0).mean(),
                    g[name + "_bouts"].mean(),
                    (g[name + "_death"] == 1).sum(),
                    (g[name + "_death"] == 2).sum(),
                ]
            )
    print(
        "Twelve-bout survival conditional on a complete donor schedule, including deaths in the other copies.\n"
    )
    table("Donor Copy Available Alive% Bouts Debit-deaths Settlement-deaths", survival)
    c.loc[~c.complete, fields] = np.nan
    c.to_csv(
        OUT / "effects.csv.gz", index=False, compression={"method": "gzip", "mtime": 0}
    )
    z = f[(f.offset == 12) & (f.context < 4)].copy()
    z["pattern"] = c[c.donor == 0].pattern.values
    return z


class Study:
    def __init__(self):
        self.est = {}
        self.panel = {}
        self.support = {}
        rng = np.random.Generator(np.random.PCG64(162016))
        self.w = np.array(
            [
                np.bincount(row, minlength=128)
                for row in rng.integers(128, size=(10000, 128))
            ]
        )

    def save(self, name, point, draw):
        self.est[name] = (point, *np.percentile(draw, [2.5, 97.5], method="linear"))

    def mean(self, name, values):
        a = np.asarray(values, dtype=float)
        assert len(a) == 128
        self.panel[name] = a
        self.save(name, a.mean(), self.w @ a / 128)

    def ratio(self, name, g, values):
        n = np.bincount(g.panel, minlength=128)
        num = np.bincount(
            g.panel, weights=np.asarray(values, dtype=float), minlength=128
        )
        self.panel[name + " n"] = n
        self.panel[name + " sum"] = num
        denom = self.w @ n
        point = num.sum() / len(g) if len(g) else np.nan
        draw = (self.w @ num) / denom if denom.min() else np.full(10000, np.nan)
        self.save(name, point, draw)
        return np.r_[point, draw]

    def check_support(self, name, sel, total, minimum):
        self.support[name] = [
            len(sel),
            100 * len(sel) / total,
            sel.panel.nunique(),
            len(sel) >= total * minimum and sel.panel.nunique() >= 64,
        ]

    def report(self):
        print("## Support and ordered checks\n")
        table(
            "Stratum Count Assigned% Panels Supported",
            ([k, *v] for k, v in self.support.items()),
        )
        gates = []

        def check(rank, key, margin, support=(), equivalence=False):
            point, lo, hi = self.est[key]
            if not all(self.support[k][-1] for k in support):
                result = "Insufficient support"
            elif not np.isfinite(lo + hi):
                result = "Inconclusive"
            elif equivalence:
                result = (
                    "Pass"
                    if lo > -margin and hi < margin
                    else ("Miss" if hi <= -margin or lo >= margin else "Inconclusive")
                )
            else:
                result = (
                    "Pass"
                    if lo > margin
                    else ("Miss" if hi <= margin else "Inconclusive")
                )
            gates.append(
                [
                    rank,
                    key,
                    ("±" if equivalence else ">") + str(margin),
                    point,
                    lo,
                    hi,
                    result,
                ]
            )

        check(1, "A minus P", 2)
        for group, rank in [("All", 2), ("Free", "Free check")]:
            support = [group + " " + s for s in ["1010", "1100"]]
            for label, margin in [
                ("balanced", 55),
                ("advantage", 5),
                ("1010", 50),
                ("1100", 50),
            ]:
                check(rank, group + " " + label, margin, support)
        check(3, "A minus Api", 0)
        supports = ["1010 sampled", "1100 sampled"]
        for cls in ["1010", "1100"]:
            check(3, cls + " disagreement", 5, [cls + " sampled"])
        check(3, "Clean gain", 0, supports)
        check(4, "All gain", 0)
        check(4, "All center", 0, ["center"])
        check(4, "All net", 0)
        check("Evidence", "All memory", 0)
        for arm in ["T", "N", "C", "G", "R", "S"]:
            check(5, "A minus " + arm, -2 if arm in ["R", "S"] else 0)
        for branch in ["Reversal", "Sham"]:
            check(5, branch + " A minus G", -2)
        check(5, "Retained A minus R", -5)
        check(6, "Available b+48 A minus P", 0)
        for label in ["A→B", "B→A"]:
            check(6, label + " A minus P", 0)
        check(6, "Direction gap", 5, equivalence=True)
        print(
            "All rows after the first missed or inconclusive main check are exploratory. Free and evidence checks concern separate claims. The primary margin of 2 points is 81.92 bouts.\n"
        )
        table("Order Measure Margin Estimate Lower Upper Check", gates)
        print("## Paired estimates\n")
        table(
            "Measure Estimate Lower Upper", ([name, *v] for name, v in self.est.items())
        )
        pd.DataFrame(self.panel).to_csv(OUT / "panels.csv", index_label="panel")
        pd.DataFrame.from_dict(
            self.est, orient="index", columns=["estimate", "lower", "upper"]
        ).to_csv(OUT / "intervals.csv", index_label="measure")


def life_tests(x, s):
    v = x["v"]
    for i, name in enumerate(ARMS):
        s.mean("Lifetime " + name, means(v[:, :, i]))
        if i:
            s.mean("A minus " + name, means(v[:, :, 0] - v[:, :, i]))
    s.mean("A minus P bouts", s.panel["A minus P"] * 40.96)
    s.mean(
        "End survival A minus A0",
        100
        * means((x["death"][:, :, 0] == 0).astype(float) - (x["death"][:, :, 6] == 0)),
    )
    for label, sl in [
        ("Reversal", slice(4)),
        ("Sham", slice(4, 8)),
        ("Free", slice(0, 8, 2)),
        ("Paid", slice(1, 8, 2)),
    ]:
        for i in range(1, 10):
            s.mean(label + " A minus " + ARMS[i], means(v[:, sl, 0] - v[:, sl, i]))
    for old, name in enumerate(["A→B", "B→A"]):
        a = v[x["old"][:, 0, 0] == old]
        s.mean(name + " A minus P", means(a[:, :, 0] - a[:, :, 1]))
    s.mean("Direction gap", s.panel["A→B A minus P"] - s.panel["B→A A minus P"])
    retained = x["switch"][:, :4] - x["switch"][:, 4:]
    s.mean("Retained A minus R", means(retained[:, :, 0] - retained[:, :, 8]))
    print("## Preserving opportunities\n")
    print(
        "The denominator is 262,144 lives per arm at each offset, including every collapse. Remaining tokens condition on being alive just before that attempt. Stranded tokens are measured at death among collapsed lives.\n"
    )
    rows = []
    for offset, field in [(0, "before"), (12, "at12"), (48, "at48")]:
        alive = x["bouts"] >= x["boundary"] + offset
        left = 64 - x[field]
        ready = 100.0 * (alive & (left > 0))
        s.mean(
            f"Available b+{offset} A minus P", means(ready[:, :, 0] - ready[:, :, 1])
        )
        for j, arm in enumerate(ARMS):
            live = alive[:, :, j]
            dead = x["death"][:, :, j] != 0
            rows.append(
                [
                    arm,
                    offset,
                    100 * live.mean(),
                    ready[:, :, j].mean(),
                    100 * (live & (left[:, :, j] >= 8)).mean(),
                    left[:, :, j][live].mean(),
                    (64 - x["tokens"][:, :, j])[dead].mean(),
                ]
            )
    table("Arm Offset Alive% ≥1% ≥8% Remaining Stranded", rows)
    print(
        "Slot spending before and from b includes fatal attempts. The last column is actual debit beyond the base charge per life. S slots may involve no marker change.\n"
    )
    table(
        "Arm Before-b From-b Paid-fees",
        (
            [
                arm,
                x["before"][:, :, j].mean(),
                (x["tokens"][:, :, j] - x["before"][:, :, j]).mean(),
                (x["debit"][:, :, j] - 2 * x["bouts"][:, :, j]).mean(),
            ]
            for j, arm in enumerate(ARMS)
        ),
    )


def attribution_tests(z, s):
    print("## Sensor check on the factual reversal window\n")
    print(
        "Code 0 predicts 1010 and code 2 predicts 1100. Neutral earns half credit. The shuffled expectation enumerates every subset, including the realized allocation. Signed scores count all assigned prefixes, giving zero to other patterns and unavailable observations.\n"
    )
    rows = []
    for label, a in [
        ("All", z),
        ("Free", z[z.price == 0]),
        ("Paid", z[z.price == 4]),
        ("A→B", z[z.old == 0]),
        ("B→A", z[z.old == 1]),
        ("Two each", z[z.n.between(2, 10)]),
    ]:
        scores = []
        shuffled = []
        for cls, target in [(10, 0), (12, 2)]:
            g = a[a.pattern == cls]
            key = label + " " + format(cls, "04b")
            if label != "Two each":
                s.check_support(key, g, len(a), 0.01)
            correct = 100.0 * (g.code == target) + 50.0 * (g.code == 1)
            exp = 100 * g[f"p{target}"] + 50 * g.p1
            scores.append(s.ratio(key, g, correct))
            shuffled.append(s.ratio(key + " shuffled", g, exp))
            decided = g.code != 1
            rows.append(
                [
                    label,
                    format(cls, "04b"),
                    len(g),
                    *((g.code == i).sum() for i in range(3)),
                    100 * decided.mean(),
                    correct.mean(),
                    exp.mean(),
                    correct[decided].mean(),
                ]
            )
        balanced = (scores[0] + scores[1]) / 2
        expected = (shuffled[0] + shuffled[1]) / 2
        for name, vals in [
            ("balanced", balanced),
            ("expected", expected),
            ("advantage", balanced - expected),
        ]:
            s.save(label + " " + name, vals[0], vals[1:])
    table(
        "Group Pattern N Predict-1010 Abstain Predict-1100 Coverage% Score% Shuffled% Decided-only%",
        rows,
    )
    signed = np.where(
        z.pattern == 10, 1 - z.code, np.where(z.pattern == 12, z.code - 1, 0)
    )
    s.mean("Signed per 100 prefixes", means(100 * signed))
    rows = []
    for cls in [10, 12]:
        label = format(cls, "04b")
        g = z[z.pattern == cls]
        eligible = g[g.reason == 0]
        mixed = g[g.mixed]
        sampled = mixed[mixed.sampled]
        s.check_support(label + " mixed", mixed, len(z), 0.005)
        s.check_support(label + " sampled", sampled, len(z), 0.005)
        s.ratio(label + " disagreement", sampled, 100 * sampled.flip)
        for name, a in [("Eligible", eligible), ("Mixed", mixed), ("Sampled", sampled)]:
            rows.append(
                [
                    label,
                    name,
                    len(a),
                    100 * a.flip.mean(),
                    100 * (a.a0 < a.a2).mean(),
                    100 * (a.a0 > a.a2).mean(),
                    100 * a.sampled.mean(),
                ]
            )
        for col in ["gain", "net", "memory"]:
            s.ratio(label + " conditional " + col, g, g[col])
            s.mean(
                label + " assigned " + col,
                means(z[col].where(z.pattern == cls, 0).values),
            )
    s.mean("Clean gain", means(z.gain.where(z.pattern.isin([10, 12]), 0).values))
    table(
        "Pattern Stratum N Disagree% Follow→redirect% Redirect→follow% Both-rows-sampled%",
        rows,
    )


def timing(f, s):
    print("## Decision opportunities\n")
    print(
        "Each position is counted once at its offset. F, X and M are conditional on eligibility. Paired estimates include zero contributions for every unavailable position. The horizon is 256 attempts. Rate is the difference in redirect percentage. Center subtracts the matched group mean difference in rate.\n"
    )
    groups = [
        ("All", f),
        ("Reversal", f[f.context < 4]),
        ("Sham", f[f.context >= 4]),
        ("b+12", f[f.offset == 12]),
        ("b+48", f[f.offset == 48]),
        ("Free", f[f.price == 0]),
        ("Paid", f[f.price == 4]),
        ("A→B", f[f.old == 0]),
        ("B→A", f[f.old == 1]),
    ]
    rows = []
    for label, g in groups:
        a = g[g.reason == 0]
        rows.append(
            [
                label,
                len(g),
                *((g.reason == i).sum() for i in [1, 2, 3]),
                len(a),
                a.mixed.sum(),
                100 * a.d.mean(),
                *(100 * a[c].mean() / 256 for c in "FXM"),
            ]
        )
        for col in [
            "gain",
            "net",
            "memory",
            "rate",
            "center",
            "rotation",
            "rot_center",
            "exact",
            "nocap",
        ]:
            s.mean(label + " " + col, g.groupby("panel")[col].mean().values)
    table(
        "Group Assigned Dead Exhausted Incomplete Eligible Mixed Redirect% F% X% M%",
        rows,
    )
    for key in ["center", "exact", "nocap", "rot_center"]:
        s.check_support(key, f[f[key + "_support"]], len(f), 0.01)
    a = f[f.reason == 0]
    table(
        "Code Lookups Ties Unseen Both-sampled Mean-Q-gap Redirect%",
        (
            [
                i,
                len(a),
                (a[f"gap{i}"] == 0).sum(),
                ((a[f"n0_{i}"] + a[f"n1_{i}"]) == 0).sum(),
                ((a[f"n0_{i}"] > 0) & (a[f"n1_{i}"] > 0)).sum(),
                a[f"gap{i}"].mean(),
                100 * a[f"a{i}"].mean(),
            ]
            for i in range(3)
        ),
    )


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Assertions required")
    OUT = Path(sys.argv[2]) if len(sys.argv) > 2 else Path.cwd()
    q = training()
    x, scores, reasons = panels(q)
    print("# Stage 16 · Exploration, environment and viability\n")
    print(
        "[Interpretation and reproduction](NOTES.md) · [Approved design](DESIGN.md) · [Intervals](intervals.csv) · [Panels](panels.csv) · [Survival](survival.csv)\n"
    )
    print(
        "128 panels, 32,768 fresh held-out roots and eight contexts each. Every policy includes all 262,144 lives. Pointwise 95% paired intervals resample whole panels 10,000 times with PCG64 seed 162016 and linear percentiles. Differences are in percentage points unless stated otherwise.\n"
    )
    s = Study()
    life_tests(x, s)
    print("Reconstructing windows", file=sys.stderr, flush=True)
    f = diagnostics(x, q)
    z = factorial(x, f)
    attribution_tests(z, s)
    timing(f, s)
    s.report()
    secondary(x, scores, reasons, q)
    print("See [full precision](intervals.csv) for all threshold comparisons.")
