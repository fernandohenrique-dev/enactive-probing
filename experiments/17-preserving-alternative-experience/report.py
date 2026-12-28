"""Render the frozen Stage 17 decision sequence and descriptive tables."""

import csv, sys
from pathlib import Path


base = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent
with (base / "intervals.csv").open() as f:
    rows = {
        x["measure"]: {k: float(v) for k, v in x.items() if k != "measure"}
        for x in csv.DictReader(f)
    }


def est(key):
    return rows[key]["estimate"]


def num(key):
    return int(round(rows[key]["numerator"] / 100))


def ci(key):
    v = rows[key]
    return f"{v['estimate']:+.3f} [{v['low']:+.3f}, {v['high']:+.3f}]"


def table(head, records):
    print()
    print("| " + " | ".join(head) + " |")
    print("| " + " | ".join(["---"] * len(head)) + " |")
    for row in records:
        print("| " + " | ".join(map(str, row)) + " |")
    print()


def gate(key, rule, limit):
    x = rows[key]
    lo, hi = x["low"], x["high"]
    if rule == ">":
        passed, miss = lo > limit, hi <= limit
    elif rule == "<":
        passed, miss = hi < limit, lo >= limit
    elif rule == "inside":
        passed, miss = lo > -limit and hi < limit, hi <= -limit or lo >= limit
    else:
        passed = lo == hi == limit
        miss = not passed
    return "Pass" if passed else "Miss" if miss else "Inconclusive"


print(
    """# Stage 17 · Does keeping a recent sample help the agent recognize change?

[Interpretation and reproduction](NOTES.md) · [Approved protocol](DESIGN.md) · [Verification](AUDIT.md) · [All paired intervals](intervals.csv) · [Panel contributions](panels.csv) · [Survival curves](survival.csv)

**The primary target was missed.** The difference in recognition at 48 bouts was positive but its entire 95% interval was below +1 point. The central claim is unconfirmed. All subsequent checks are exploratory.

H reads recent physical visits. A reads lifetime exposure. Each trained policy has 144 states and 288 action values. There were 128 panels, 32,768 held-out roots and four settings per root. Each arm includes all 131,072 paired starting conditions and 262,144 lives, including every collapse.

## The six ordered decisions

Differences are in percentage points. The brackets show paired 95% percentile intervals from 10,000 whole-panel resamples. Decisions use the unrounded endpoints. Each row requires all its checks and the applicable support checks below. A pass on a later check cannot reverse an earlier miss."""
)
gates = [
    (1, "Net recognition at +48", "recognition48 H-A", ">", 1),
    (1, "Positive component", "positive48 H-A", ">", 0),
    (1, "Sham false switches", "switch48.1 H-A", "<", 1),
    (2, "Lifetime overall", "v H-A", ">", -2),
    (2, "Lifetime in reversal", "v0 H-A", ">", -2),
    (2, "Lifetime in sham", "v1 H-A", ">", -2),
    (2, "Alive at end", "end H-A", ">", -2),
    (2, "Alive with token at +48, reversal", "token48.0 H-A", ">", -2),
    (2, "Alive with token at +48, sham", "token48.1 H-A", ">", -2),
    (3, "Readiness before change", "readiness H-A", ">", 5),
    (3, "Readiness H − H1", "readiness H-H1", ">", 0),
    (3, "Readiness, boundary 193–256", "readiness difference block3", ">", 0),
    (3, "Supported absent − present", "supported bit 256", ">", 5),
    (3, "Untrained absent − present", "bit 0", "=", 0),
    (4, "Earlier behavior under A, HA − AA", "HA-AA", ">", 0),
    (4, "Intact H − recent omission", "intact-minus", ">", 0),
    ("4 optional", "Older − recent omission", "older-minus", ">", 0),
    (5, "Recognition H − D", "recognition48 H-D", ">", 0),
    (5, "Recognition H − K", "recognition48 H-K", ">", 0),
    (5, "Recognition H − Y", "recognition48 H-Y", ">", 0),
    (5, "Lifetime H − G", "v H-G", ">", -2),
    (5, "Lifetime H − R", "v H-R", ">", -2),
    (6, "Recognition A→B", "direction0", ">", 0),
    (6, "Recognition B→A", "direction1", ">", 0),
    (6, "Direction difference", "direction difference", "inside", 5),
    (6, "Retained switching at horizon", "retained H-A", ">", -2),
]
table(
    [
        "Order",
        "Check (H − A unless stated)",
        "Estimate [95% interval]",
        "Rule",
        "Outcome",
    ],
    [
        (
            order,
            title,
            ci(k),
            f"inside ±{lim}" if rule == "inside" else f"{rule} {lim}",
            gate(k, rule, lim),
        )
        for order, title, k, rule, lim in gates
    ],
)
print(
    "Support requires at least 1% of all 131,072 assigned prefixes and at least 64 panels. Both bit levels require training observations for both actions in both rows."
)
with (base / "panels.csv").open() as f:
    support = {
        k: 0
        for k in [
            "bit 256 supported0",
            "bit 256 supported1",
            "omission eligible",
            "distinct",
        ]
    }
    for r in csv.DictReader(f):
        if r["measure"] in support and float(r["numerator"]) > 0:
            support[r["measure"]] += 1
table(
    ["Support", "Prefixes", "Share", "Panels", "Outcome"],
    [
        (
            title,
            f"{num(k):,}",
            f"{est(k):.3f}%",
            n,
            "Pass" if est(k) >= 1 and n >= 64 else "Insufficient",
        )
        for title, (k, n) in zip(
            ["Absent", "Present", "Recent removal", "Distinct older pair"],
            support.items(),
        )
    ],
)
print(
    """## How to read the score

Before the boundary the learner must prefer the old site. Both branches must still be alive at assessment. A visit followed by a strict preference for the new site in reversal, together with a strict old preference in sham, earns +100. The opposite combination earns −100. All other pairs earn zero. These are net points per hundred assignments, distinct from classification accuracy.

H1 clamps H's input to present. D tracks recent redirects. K redirects whenever the comparison would lapse and a token remains. Y uses another root's sham schedule. G always follows. R schedules one random slot per 64 bouts."""
)
arms = "H A D H1 K Y G R".split()


deaths = {
    a: sum(
        num(f"{a} {j} {cause}")
        for j in ("reversal", "sham")
        for cause in ("debitDeath", "settlementDeath")
    )
    for a in arms
}
survivors = dict.fromkeys(arms, 0)
with (base / "survival.csv").open() as f:
    for x in csv.DictReader(f):
        if x["t"] == "4096":
            survivors[x["arm"]] += int(x["alive"])
for a in arms:
    assert deaths[a] + survivors[a] == 262144
    assert abs(est("end " + a) - 100 * survivors[a] / 262144) < 1e-10


def nums(keys):
    return [f"{est(k):.3f}" for k in keys]


table(
    [
        "Policy",
        "Ready %",
        "Positive pairs",
        "Negative pairs",
        "Net +48",
        "Bouts alive",
        "Lifetime %",
        "Survived %",
        "Collapses",
    ],
    [
        (
            arm,
            f"{est('b '+arm+' ready'):.3f}",
            f"{num('positive48 '+arm):,}",
            f"{num('negative48 '+arm):,}",
            f"{est('recognition48 '+arm):.3f}",
            f"{est('v '+arm)*40.96:,.2f}",
            *nums(["v " + arm, "end " + arm]),
            f"{deaths[arm]:,}",
        )
        for arm in arms
    ],
)
print("## Time and starting conditions")
table(
    ["Checkpoint or stratum", "Recognition H − A"],
    [
        (name, ci(k))
        for name, k in [
            ("12 bouts", "recognition12 H-A"),
            ("48 bouts", "recognition48 H-A"),
            ("256 bouts", "recognition256 H-A"),
            ("Horizon", "recognition4096 H-A"),
            ("Common living support only at +48", "common support H-A"),
            ("Reserve 64", "reserve0"),
            ("Reserve 192", "reserve1"),
            ("Surcharge 0", "price0"),
            ("Surcharge 4", "price1"),
        ]
    ],
)
print(
    "The horizon score uses preference immediately before the boundary. The separate retained-switching check uses the preference after acquisition and subtracts sham from reversal, as in Stage 16."
)
table(
    ["Boundary", "Readiness H %", "Readiness A %", "H − A"],
    [
        (
            f"{64*i+1}–{64*(i+1)}",
            *nums([f"ready block{i} H", f"ready block{i} A"]),
            ci("readiness difference block" + str(i)),
        )
        for i in range(4)
    ],
)
print("## Sensor and history interventions")
table(
    [
        "Epoch",
        "Absent only %",
        "Present only %",
        "Net redirect contrast",
        "Supported net",
    ],
    [
        (
            i,
            *nums(["bit forward " + i, "bit reverse " + i]),
            ci("bit " + i),
            ci("supported bit " + i),
        )
        for i in ["0", "64", "256"]
    ],
)
print(
    "The first two percentages count redirects selected for only one of the two input values on the same frozen H snapshots. Unavailable and unsupported assignments contribute zero in the supported estimate."
)
table(
    ["Earlier policy", "Later policy", "Recognition at +48"],
    [(k[0], k[1], ci("copy " + k)) for k in ["HH", "HA", "AH", "AA"]],
)
table(
    ["Intervention", "Difference"],
    [
        (k, ci(k))
        for k in [
            "HA-AA",
            "HH-AH",
            "HH-HA",
            "AH-AA",
            "intact-minus",
            "conditional intact-minus",
            "older-minus",
            "conditional older-minus",
            "distinct only older-minus",
        ]
    ],
)
print(
    "The first letter identifies the history through the last pre-boundary bout. The second identifies the continuation. “Minus” denotes the recent record omission. Conditional estimates use only eligible prefixes. Identical and absent older controls stay in the overall denominator."
)
print("\n## Opportunity and survival")
table(
    [
        "Arm",
        "Branch",
        "Lifetime %",
        "End alive %",
        "Redirects before",
        "From boundary",
        "Per 1,000 pooled",
        "Per 1,000 equal life",
        "New visit %",
        "Mean delay¹",
        "Debit deaths",
        "Settlement deaths",
    ],
    [
        (
            arm,
            j,
            *nums(
                [
                    f"{arm} {j} {key}"
                    for key in [
                        "V",
                        "end",
                        "before",
                        "fromBoundary",
                        "pooledRate",
                        "equalRate",
                        "observed",
                        "firstLatency",
                    ]
                ]
            ),
            *[
                f"{num(f'{arm} {j} {cause}'):,}"
                for cause in ["debitDeath", "settlementDeath"]
            ],
        )
        for arm in arms
        for j in ["reversal", "sham"]
    ],
)
print(
    "¹ Mean bouts to first observed feedback at the new site among lives receiving it, counting the boundary bout as one. The preceding column uses all lives."
)
table(
    [
        "Schedule H − Y",
        "Planned slots",
        "Realized slots",
        "Before boundary",
        "Actual fee units",
    ],
    [
        (j, *[ci(j + " " + k + " H-Y") for k in ["planned", "spent", "before", "fee"]])
        for j in ["reversal", "sham"]
    ],
)
print("## Twelve-bout energy audit")
table(
    [
        "Surcharge",
        "Complete sets",
        "Mapping",
        "Fee in reversal",
        "Fee in sham",
        "Action in reversal",
        "Action in sham",
    ],
    [
        (
            4 * i,
            int(rows[f"energy {i} mapping"]["denominator"]),
            *[
                ci(f"energy {i} " + k)
                for k in ["mapping", "fee0", "fee1", "action0", "action1"]
            ],
        )
        for i in [0, 1]
    ],
)
print(
    "Units are reserve points over complete sets of six matched copies. Mapping compares ordinary sham with ordinary reversal. Fee compares waived with paid. Action compares ordinary with waived. Truncated sets cannot identify those contrasts. Their counts remain in the archive."
)
print("## Matched stay-or-leave accuracy")
print(
    f"Acquisition accuracy was {est('acquisition accuracy'):.3f}%. Each cell below gives survivor accuracy followed by alive-and-correct over the full assigned denominator, both in percent."
)
table(
    ["Arm", "Branch", "64", "256", "1,024", "4,096"],
    [
        (
            arm,
            j,
            *[
                " / ".join(
                    nums(
                        [
                            f"{arm} {j} {metric}{t}"
                            for metric in ["accuracy", "aliveCorrect"]
                        ]
                    )
                )
                for t in [64, 256, 1024, 4096]
            ],
        )
        for arm in arms
        for j in ["reversal", "sham"]
    ],
)

print(
    "All results after the first miss are exploratory. See [the interpretation](NOTES.md) for the limits of these comparisons."
)
