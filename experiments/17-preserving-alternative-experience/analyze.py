"""Stage 17 paired analysis. Each statistic retains a numerator and denominator per panel."""

import csv
from pathlib import Path
import sys
import numpy as np
import pandas as pd

if not __debug__:
    raise RuntimeError("Assertions required")
base, dest = map(Path, sys.argv[1:3])
dest.mkdir(parents=True, exist_ok=True)
arms = "H A D H1 K Y G R".split()
names = ["reversal", "sham"]
blocks = []
survival = np.zeros((8, 8, 4097), dtype=np.int64)
rows = []
counts = []


def add(label, x, mask=None, scale=100):
    # Keep paired differences at the assignment level before panel averaging.
    x = np.asarray(x, dtype=float)
    if mask is None:
        mask = np.ones_like(x, dtype=bool)
    assert x.shape == (8192,) and mask.shape == x.shape and np.isfinite(x).all()
    ratio(label, x * mask * scale, mask)


def ratio(label, n, d):
    assert label not in data, label
    data[label] = np.stack(
        [np.asarray(v, dtype=float).reshape(8, -1).sum(1) for v in (n, d)], axis=1
    )


def read(name):
    return pd.read_csv(base / f"{name}-{start:03}.csv.gz", keep_default_na=False)


def score(pre, r, s, vr, vs):
    valid = (pre >= 0) & (pre < 16) & (r >= 0) & (s >= 0)
    return (valid & vr & (r > 16) & (s < 16)).astype(int) - (
        valid & vs & (s > 16) & (r < 16)
    ).astype(int)


def win(frame, tag, arm):
    e, t, n, m, r, c, reason = [
        frame[col].to_numpy()
        for col in ["energy", "tokens", "n", "markers", "actions", "commands", "reason"]
    ]
    live = e > 0
    full = live & (n == 12)
    feasible = full & (t > 0)
    bothm = (m > 0) & (m < 4095)
    bothr = (r > 0) & (r < 4095)
    ready = feasible & bothm & bothr
    prefix = tag + " " + arm + " "
    for name, v in [
        ("dead", ~live),
        ("exhausted", live & (t == 0)),
        ("incomplete", live & (t > 0) & (n < 12)),
        ("full", feasible),
        ("bothSites", full & bothm),
        ("bothActions", full & bothr),
        ("aliveToken", live & (t > 0)),
        ("ready", ready),
        ("bothRegardless", full & bothm & bothr),
        (
            "strict",
            feasible & (pop[m] >= 2) & (pop[m] <= 10) & (pop[r] >= 2) & (pop[r] <= 10),
        ),
        ("decline", full & (reason >= 2)),
        ("unmixed", full & (reason == 2)),
        ("tieReturn", full & (reason == 3)),
        ("usable", full & (reason >= 4)),
        ("nondecline", full & (reason == 1)),
    ]:
        add(prefix + name, v)
    for a in [0, 1]:
        for b0 in [0, 1]:
            add(
                prefix + f"sites{a}actions{b0}", feasible & (bothm == a) & (bothr == b0)
            )
    for site, vis in [("A", 4095 ^ m), ("B", m)]:
        distinct = ((vis & c) > 0).astype(int) + ((vis & (4095 ^ c)) > 0)
        for j in range(3):
            add(prefix + f"{site}commands{j}", full & (distinct == j))
    add(prefix + "tokens", t, live, 1)
    add(prefix + "usableGivenDecline", reason >= 4, full & (reason >= 2))
    return ready, live & (t > 0)


pop = np.array([i.bit_count() for i in range(4096)])
for start in range(0, 128, 8):
    data = {}
    print("Panels", start, "to", start + 7, file=sys.stderr, flush=True)
    roots = np.repeat(np.arange(540000 + start * 256, 540000 + (start + 8) * 256), 4)
    settings = np.tile(np.arange(4), 2048)

    def keys(d):
        return (d.root.to_numpy() - roots[0]) * 4 + d.context.to_numpy() % 4

    def indexed(d):
        idx = keys(d)
        assert len(np.unique(idx)) == len(idx)
        return d.set_index(idx).reindex(np.arange(len(roots)))

    def sub(frame, arm, j):
        return indexed(frame[(frame.arm == arm) & (frame.context // 4 == j)])

    tr = read("training")
    tables = read("tables")
    assert len(tr) == 8 * 256 * 3 and len(tables) == 8 * 144 * 10
    assert (tables.groupby(["controller", "arm", "epoch"]).state.nunique() == 144).all()
    assert (tables.loc[tables.epoch == 0, ["q0", "q1", "n0", "n1"]] == 0).all().all()
    for arm in arms[:3]:
        tr0 = tr[tr.arm == arm].sort_values("root")
        assert np.array_equal(
            tr0.root, np.arange(500000 + start * 256, 500000 + (start + 8) * 256)
        )
        assert (
            tr0.groupby(
                [(tr0.root - 500000) // 256, "old", "polarity", "context"]
            ).size()
            == 8
        ).all()
        for epoch in (64, 256):
            q = tables[(tables.arm == arm) & (tables.epoch == epoch)]
            np.testing.assert_array_equal(
                (q.n0 + q.n1).to_numpy().reshape(8, 144).sum(1),
                tr0.bouts.to_numpy().reshape(8, 256)[:, :epoch].sum(1),
            )
    life = read("lives")
    stats = read("stats")
    slots = read("slots")
    for frame in [stats, slots]:
        assert life[["root", "context", "arm"]].equals(
            frame[["root", "context", "arm"]]
        )
    life = pd.concat([life, stats.iloc[:, 3:], slots[["times"]]], axis=1)
    assert len(life) == 8192 * 16
    assert (
        (
            life.warm
            + life.stable
            + life.unmixed
            + life.tie
            + life.lower
            + life.higher
            + life.neutral
        )
        == life.bouts
    ).all()
    assert (
        life.energy
        == 64
        + 128 * (life.context % 4 // 2)
        - life.debit
        + life.pay
        - life.spill
        + life.loss
    ).all()
    assert (life.debit == life.base + life.fee).all() and (
        life.base == 2 * life.bouts
    ).all()
    assert (life.death.eq(0) == life.energy.gt(0)).all()
    assert (life.final_new.eq(-1) == life.energy.eq(0)).all()
    life["spent"] = life.marker + life.both
    assert (life.spent == life.times.str.count(r"\.")).all() and life.spent.max() <= 64
    assert (life.fee <= life.spent * 4 * (life.context % 2)).all()
    assert (life.planned >= life.spent).all()
    assert (life.neither + life.command == 0).all()
    assert (
        life.groupby("root")[["old", "polarity", "boundary", "initial_new"]]
        .nunique()
        .eq(1)
        .all()
        .all()
    )
    ref = sub(life, "H", 0)
    assert np.array_equal(ref.root, roots) and np.array_equal(ref.context, settings)
    old = ref.old.to_numpy()
    b = ref.boundary.to_numpy()
    assert ((b >= 1) & (b <= 256)).all()
    groups = ref[ref.context == 0].groupby(
        [(ref.root - 540000) // 256, "old", "polarity"]
    )
    assert len(groups) == 32 and (groups.size() == 64).all()
    donor = {}
    for _, fr in groups:
        group = fr.root.to_numpy()
        donor.update(zip(group, group[np.arange(64) ^ 1]))
    planned = sub(life, "H", 1)
    idx = (ref.root.map(donor).to_numpy() - roots[0]) * 4 + settings
    donor_plan = planned.times.to_numpy()[idx]
    for j in range(2):
        y = sub(life, "Y", j)
        assert (y.donor == roots[idx]).all() and (
            y.planned == planned.spent.to_numpy()[idx]
        ).all()
        for plan, actual, length, bound, prior in zip(
            donor_plan, y.times, y.bouts, b, y.planned_before
        ):
            seq = np.cumsum([int(d, 16) for d in plan.split(".")[:-1]])
            assert (seq < bound).sum() == prior and actual == "".join(
                d + "." for d, t in zip(plan.split("."), seq) if t <= length
            )
    for arm in arms[:4]:
        actual = life[life.arm == arm].groupby((life.root - 540000) // 256).bouts.sum()
        occ = (
            tables[(tables.epoch == 256) & (tables.arm == arm)]
            .groupby("controller")
            .occupancy.sum()
        )
        assert (occ == actual).all()
    windows = read("windows")
    assert len(windows) == 8192 * 8 * 7
    checkpoints = {o: windows[windows.offset == o] for o in [0, 12, 48, 256]}
    scores = read("scores")
    assert (scores.stay + scores.leave == scores.minor + scores.major).all()
    pre = scores[scores.t == 0].sort_values("root")
    assert len(pre) == 2048
    add("acquisition accuracy", np.repeat((pre.stay + pre.leave).to_numpy() / 64, 4))
    result = {}
    for ai, arm in enumerate(arms):
        x = {}
        pre = sub(checkpoints[0], arm, 0)
        pr = pre.new.to_numpy()
        x["readiness"], _ = win(pre, "b", arm)
        x["pre"] = pr
        add("strict old " + arm, (pr >= 0) & (pr < 16))
        add("tie b " + arm, pr == 16)
        for i in range(4):
            add(f"ready block{i} " + arm, x["readiness"], (b - 1) // 64 == i)
        legs = []
        for j, branch in enumerate(names):
            z = sub(life, arm, j)
            assert (z.root == roots).all() and (z.context == settings + 4 * j).all()
            assert (pr >= 0).tolist() == (z.bouts >= b).tolist()
            v = {col: z[col].to_numpy() for col in z if col != "times"}
            legs.append(v)
            n = v["bouts"]
            dead = v["death"]
            first = v["first"]
            assert ((first == 0) | ((first >= b) & (first <= n))).all()
            for kk in range(4):
                survival[ai, j * 4 + kk] += np.bincount(
                    n[(dead > 0) & (settings == kk)], minlength=4097
                )
            prefix = f"{arm} {branch} "
            alive = dead == 0
            spent = v["spent"]
            x["v" + str(j)] = n / 4096
            x["end" + str(j)] = alive.astype(float)
            x["ret" + str(j)] = (
                (v["initial_new"] < 16) & (first > 0) & (v["final_new"] > 16)
            )
            for name, y0 in [
                ("V", n / 4096),
                ("end", alive),
                ("debitDeath", dead == 1),
                ("settlementDeath", dead == 2),
                ("exhausted", spent == 64),
                ("none", spent == 0),
                ("observed", first > 0),
                ("retained", x["ret" + str(j)]),
            ]:
                add(prefix + name, y0)
            for key in [
                "bouts",
                "area",
                "energy",
                "base",
                "fee",
                "pay",
                "spill",
                "loss",
                "debit",
                "spent",
                "before",
                "planned",
                "planned_before",
                "warm",
                "stable",
                "unmixed",
                "tie",
                "lower",
                "higher",
                "ordinary",
            ]:
                add(prefix + key, v[key] / (4096 if key == "area" else 1), scale=1)
            add(prefix + "fromBoundary", spent - v["before"], scale=1)
            add(prefix + "unusedSlots", v["planned"] - spent, scale=1)
            add(prefix + "stranded", 64 - spent, ~alive, 1)
            add(prefix + "firstLatency", first - b + 1, first > 0, 1)
            add(prefix + "equalRate", spent / n, scale=1000)
            ratio(prefix + "pooledRate", 1000 * spent, n)
            for t in (64, 256, 1024, 4096):
                s = sub(scores[scores.t == t], arm, j)
                live = (n > t) | ((n == t) & alive)
                assert (s.stay.notna() == live).all()
                acc = (s.stay + s.leave).fillna(0).to_numpy() / 64
                add(prefix + f"accuracy{t}", acc, live)
                add(prefix + f"aliveCorrect{t}", acc)
            for o in (12, 48, 256, 4096):
                if o == 4096:
                    new = v["final_new"]
                else:
                    u = sub(checkpoints[o], arm, j)
                    new = u.new.to_numpy()
                    assert ((new >= 0) == (n >= b + o)).all()
                    if o <= 48:
                        _, x[f"token{o}.{j}"] = win(u, prefix + str(o), arm)
                visited = (first > 0) & ((first < b + o) if o != 4096 else True)
                initial = (pr >= 0) & (pr < 16)
                x[f"new{o}.{j}"] = new
                x[f"visit{o}.{j}"] = visited
                switch = initial & visited & (new > 16)
                x[f"switch{o}.{j}"] = switch
                for metric, y0 in [
                    ("switch", switch),
                    ("dead", new < 0),
                    ("tie", new == 16),
                    ("visit", visited),
                    ("visitNoShift", initial & visited & (new >= 0) & (new <= 16)),
                    ("shiftNoVisit", initial & ~visited & (new > 16)),
                    ("lostOld", initial & (new >= 16)),
                    ("old", (new >= 0) & (new < 16)),
                ]:
                    add(prefix + metric + str(o), y0)
        for key in ["before", "ready_sum"]:
            np.testing.assert_array_equal(legs[0][key], legs[1][key])
        add("prior readiness " + arm, legs[0]["ready_sum"] / np.maximum(b - 1, 1))
        for key in ["expiring", "refresh", "restored", "failed", "collapsed"]:
            add("through b " + key + " " + arm, legs[0][key], scale=1)
        ratio("restored share " + arm, 100 * legs[0]["restored"], legs[0]["refresh"])
        for key in ["v", "end"]:
            x[key] = (x[key + "0"] + x[key + "1"]) / 2
            add(key + " " + arm, x[key])
        x["retained"] = x["ret0"].astype(float) - x["ret1"]
        add("retained " + arm, x["retained"])
        for o in [12, 48, 256, 4096]:
            r, s = x[f"new{o}.0"], x[f"new{o}.1"]
            sc = score(pr, r, s, x[f"visit{o}.0"], x[f"visit{o}.1"])
            x[f"recognition{o}"] = sc
            x[f"positive{o}"] = sc == 1
            x[f"negative{o}"] = sc == -1
            x[f"continuous{o}"] = np.where((r >= 0) & (s >= 0), (r - s) / 32, 0)
            for label in ("recognition", "positive", "negative", "continuous"):
                add(label + str(o) + " " + arm, x[label + str(o)])
        result[arm] = x
        for kk in range(8):
            f = life[(life.arm == arm) & (life.context == kk)]
            rows.append(
                [
                    ai,
                    kk,
                    f.bouts.mean() * 100 / 4096,
                    f.spent.mean(),
                    (f.spent == 0).mean() * 100,
                ]
            )
    h, a = result["H"], result["A"]
    for other in arms[1:]:
        for name in ["recognition48", "readiness", "v", "v0", "v1", "end", "retained"]:
            add(name + " H-" + other, h[name].astype(float) - result[other][name])
    for name in [
        "positive48",
        "negative48",
        "switch48.1",
        "token48.0",
        "token48.1",
        "recognition12",
        "recognition256",
        "recognition4096",
        "continuous48",
        "ret0",
        "ret1",
    ]:
        add(name + " H-A", h[name].astype(float) - a[name])
    contrast = h["recognition48"] - a["recognition48"]
    for j in [0, 1]:
        for key, mask in [
            ("direction", old == j),
            ("price", settings % 2 == j),
            ("reserve", settings // 2 == j),
        ]:
            add(key + str(j), contrast, mask)
            add(key + str(j) + " lifetime", h["v"] - a["v"], mask)
    add("direction difference", contrast * (1 - 2 * old) * 2)
    for j in range(4):
        add(
            "readiness difference block" + str(j),
            h["readiness"].astype(int) - a["readiness"],
            (b - 1) // 64 == j,
        )
    living = np.logical_and.reduce(
        [x[f"new48.{j}"] >= 0 for j in [0, 1] for x in [h, a]]
    )
    add("common support H-A", contrast, living)

    def grid(d):
        i = (d.root.to_numpy() - roots[0]) * 4 + d.setting.to_numpy()
        assert len(set(i)) == len(d)
        return d.set_index(i).reindex(np.arange(8192))

    bits = read("bits")
    w0 = sub(checkpoints[0], "H", 0)
    elig = (w0.energy.gt(0) & w0.tokens.gt(0) & w0.n.eq(12)).to_numpy()
    for epoch in [0, 64, 256]:
        u = grid(bits[bits.epoch == epoch])
        assert (u.actual.notna() == (h["pre"] >= 0)).all()
        both = u[["n00", "n01", "n10", "n11"]].gt(0).all(axis=1).to_numpy()
        gap = (u.action0 - u.action1).fillna(0).to_numpy()
        if epoch == 0:
            assert (gap == 0).all()
        e = str(epoch)
        add("bit " + e, gap * elig)
        add("supported bit " + e, gap * elig * both)
        add("bit forward " + e, (gap > 0) & elig)
        add("bit reverse " + e, (gap < 0) & elig)
        add("both sampled " + e, both & elig)
        for j in range(2):
            flag = (u.actual == j).to_numpy() & elig
            add(f"bit {e} actual{j}", flag)
            add(f"bit {e} supported{j}", flag & both)
            add(f"gap {e} row{j}", u[f"gap{j}"].fillna(0).to_numpy(), elig, 1)
            add(f"tied {e} row{j}", u[f"gap{j}"].eq(0).to_numpy() & elig)
            add(
                f"unseen {e} row{j}",
                (u[f"n{j}0"] + u[f"n{j}1"]).eq(0).to_numpy() & elig,
            )
    # The oldest marker is unique in the window, and the other site
    # relative to the proposal is absent from the remaining eleven bouts.
    expiry = (
        elig & (u.actual.to_numpy() == 0) & np.isin(w0.markers.to_numpy(), [2048, 2047])
    )
    add("expiry at b", expiry)
    for j in [0, 1]:
        item = sub(life, "H", j)
        chosen = np.zeros(8192, dtype=bool)
        for i in np.flatnonzero(expiry):
            chosen[i] = b[i] in np.cumsum(
                [int(v, 16) for v in item.times.iloc[i].split(".")[:-1]]
            )
        failed = chosen & (item.bouts.to_numpy() == b) & (item.death.to_numpy() != 0)
        restored = (
            chosen
            & ~failed
            & (w0.tokens.to_numpy() > 1)
            & ((w0.actions.to_numpy() & 2047) != 2047)
        )
        add("expiry redirected " + str(j), chosen)
        add("expiry conditional " + str(j), chosen, expiry)
        add("expiry death " + str(j), failed)
        add("expiry restored " + str(j), restored, chosen)
        for other in ["Y", "K", "R", "G", "D", "H1", "A"]:
            ctrl = sub(life, other, j)
            for field in ["before", "spent", "planned", "planned_before", "fee"]:
                add(
                    names[j] + " " + field + " H-" + other,
                    (item[field] - ctrl[field]).to_numpy(),
                    scale=1,
                )
    fork = grid(read("forks"))
    eligible = h["readiness"] & (h["pre"] < 16)
    assert np.array_equal(eligible, fork.reason == "eligible")
    older = fork.older_cell.ge(0).to_numpy()
    different = older & fork.older_cell.ne(fork.recent_cell).to_numpy()
    assert (
        (fork.older_time[older].to_numpy() < b[older] - 12)
        & (fork.older_cell[older] // 4 == fork.recent_cell[older] // 4).to_numpy()
    ).all()
    assert (
        (fork.recent_time[eligible].to_numpy() >= b[eligible] - 12)
        & (fork.recent_time[eligible].to_numpy() < b[eligible])
    ).all()
    assert (fork.recent_cell[eligible].to_numpy() // 8 == 1 - old[eligible]).all()
    for reason in ["dead", "exhausted", "short", "coverage", "preference", "eligible"]:
        add("omission " + reason, fork.reason.eq(reason).to_numpy())
    add("distinct", different)
    add("identical", older & ~different)
    add("missing older", eligible & ~older)
    outcomes = {}
    copies = read("copies")
    for tag in ["HH", "HA", "AA", "AH", "minus", "older"]:
        df = grid(copies[copies["copy"] == tag])
        factual = a if tag.startswith("A") else h
        available = (
            older
            if tag == "older"
            else eligible if tag == "minus" else factual["pre"] >= 0
        )
        assert np.array_equal(df.preference.notna(), available)
        r, s = [df[name + "new"].fillna(-1).to_numpy() for name in "rs"]
        outcomes[tag] = score(
            factual["pre"], r, s, df.rfirst.gt(0).to_numpy(), df.sfirst.gt(0).to_numpy()
        )
        if tag in ["AA", "HH"]:
            np.testing.assert_array_equal(outcomes[tag], factual["recognition48"])
        add("copy " + tag, outcomes[tag])
        add(
            "changed preference " + tag,
            available & (df.preference.to_numpy() != factual["pre"]),
        )
        add("death " + tag, available & ((r < 0) | (s < 0)))
        add("conditional copy " + tag, outcomes[tag], available)
    assert np.array_equal(
        outcomes["minus"][older & ~different], outcomes["older"][older & ~different]
    )
    for tag, mask, delta in [
        ("HA-AA", np.ones_like(eligible), outcomes["HA"] - outcomes["AA"]),
        ("HH-AH", np.ones_like(eligible), outcomes["HH"] - outcomes["AH"]),
        ("HH-HA", np.ones_like(eligible), outcomes["HH"] - outcomes["HA"]),
        ("AH-AA", np.ones_like(eligible), outcomes["AH"] - outcomes["AA"]),
        ("intact-minus", eligible, outcomes["HH"] - outcomes["minus"]),
        ("older-minus", older, outcomes["older"] - outcomes["minus"]),
    ]:
        add(tag, delta * mask)
        if "minus" in tag:
            add("conditional " + tag, delta, mask)
            add("benefited " + tag, mask & (delta > 0))
            add("harmed " + tag, mask & (delta < 0))
            if tag == "older-minus":
                add("distinct only " + tag, delta, different)
    charge = read("charge")
    full = h["new12.0"] >= 0
    values = {}
    add("donor complete", full)
    add("donor died mid-window", (h["pre"] >= 0) & ~full)
    for j in range(2):
        for mode in ["paid", "waived", "ordinary"]:
            f = grid(charge[(charge.branch == j) & (charge["mode"] == mode)])
            assert np.array_equal(f.end.notna(), full)
            assert (
                f.end[full] == (w0.energy - f.debit + f.pay + f.loss - f.spill)[full]
            ).all()
            values[j, mode] = f.end.fillna(0).to_numpy()
            add(f"{j} {mode} truncated", f.death.gt(0).to_numpy(), full)
            if mode == "paid" and j == 0:
                np.testing.assert_array_equal(
                    values[j, mode], sub(checkpoints[12], "H", 0).energy.to_numpy()
                )
        assert np.array_equal(
            values[j, "paid"][settings % 2 == 0], values[j, "waived"][settings % 2 == 0]
        )
    complete = full & np.logical_and.reduce([v > 0 for v in values.values()])
    paid, ord0, free = (
        [values[j, mode] for j in [0, 1]] for mode in ["paid", "ordinary", "waived"]
    )
    effects = {"mapping": ord0[1] - ord0[0]}
    for j in range(2):
        effects[f"fee{j}"] = free[j] - paid[j]
        effects[f"action{j}"] = ord0[j] - free[j]
    for branch in [0, 1]:
        # Change mapping at ordinary policy or under the paid schedule.
        d = ord0[1 - branch] - paid[branch]
        np.testing.assert_array_equal(
            d,
            (1 - 2 * branch) * effects["mapping"]
            + effects[f"fee{branch}"]
            + effects[f"action{branch}"],
        )
        np.testing.assert_array_equal(
            d,
            (paid[1 - branch] - paid[branch])
            + effects[f"fee{1-branch}"]
            + effects[f"action{1-branch}"],
        )
    for j in range(2):
        mask = complete & (settings % 2 == j)
        for label, v in effects.items():
            add("energy " + str(j) + " " + label, v, mask, 1)
    blocks.append(data)
    del life, windows, checkpoints, scores, stats, slots

# Context-specific survival. Death during bout t counts in lifetime and
# removes that life from the end-of-bout curve starting at t.
curves = 32768 - survival.cumsum(axis=2)
dash = np.array(rows).reshape(16, 8, 8, 5).mean(axis=0)
with (dest / "survival.csv").open("w") as f:
    out = csv.writer(f, lineterminator="\n")
    out.writerow(["arm", "context", "t", "alive"])
    for i, arm in enumerate(arms):
        for j in range(8):
            assert abs(curves[i, j, :-1].mean() * 100 / 32768 - dash[i, j, 2]) < 1e-9
            out.writerows((arm, j, t, n) for t, n in enumerate(curves[i, j]))
dashboard = []
for i in range(8):
    for j in range(9):
        entry = dash[i, j] if j < 8 else dash[i].mean(0)
        y = curves[i, j] if j < 8 else curves[i].mean(0)
        dashboard.append([i, j, *entry[2:], *(y[::64] * 100 / 32768)])
np.savetxt(dest / "dashboard.csv", dashboard, delimiter=",", fmt="%.8f")
labels = list(blocks[0])
assert all(labels == list(part) for part in blocks)
panels = np.stack([np.concatenate([d[key] for d in blocks]) for key in labels])
with (dest / "panels.csv").open("w") as fp:
    out = csv.writer(fp, lineterminator="\n")
    out.writerow(["measure", "panel", "numerator", "denominator"])
    for label, part in zip(labels, panels):
        out.writerows((label, i, n, d) for i, (n, d) in enumerate(part))
draws = np.random.default_rng(172016).integers(128, size=(10000, 128))
weights = np.stack([np.bincount(row, minlength=128) for row in draws]).astype(float)
with (dest / "intervals.csv").open("w") as fp:
    out = csv.writer(fp, lineterminator="\n")
    out.writerow(
        ["measure", "estimate", "low", "high", "numerator", "denominator", "panels"]
    )
    for i in range(0, len(labels), 80):
        chunk = panels[i : i + 80]
        num, den = chunk.sum(axis=1).T
        with np.errstate(invalid="ignore", divide="ignore"):
            sample = (weights @ chunk[:, :, 0].T) / (weights @ chunk[:, :, 1].T)
            lo, hi = np.quantile(sample, [0.025, 0.975], axis=0)
            estimate = num / den
        for j, x in enumerate(estimate):
            out.writerow(
                [
                    labels[i + j],
                    x,
                    lo[j],
                    hi[j],
                    num[j],
                    den[j],
                    (chunk[j, :, 1] > 0).sum(),
                ]
            )
print(len(labels), "measures with paired intervals", file=sys.stderr)
