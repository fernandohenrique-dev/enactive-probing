//! Stage 17 secondary endpoints. Aggregate one shard at a time. Column
//! order is invariant across assignments, including terminal assignments.
use super::*;
use late::score;
const ARMS: [&str; 8] = ["H", "A", "D", "H1", "K", "Y", "G", "R"];
const BRANCH: [&str; 2] = ["reversal", "sham"];
const TAGS: [&str; 6] = ["HH", "HA", "AA", "AH", "minus", "older"];
const REASONS: [&str; 6] = [
    "dead",
    "exhausted",
    "short",
    "coverage",
    "preference",
    "eligible",
];
const MODES: [&str; 3] = ["paid", "waived", "ordinary"];
const OFFSETS: [usize; 4] = [12, 48, 256, 4096];
fn pos(names: &[&str], x: &str) -> usize {
    names.iter().position(|&a| a == x).unwrap()
}
#[derive(Default, Clone, Copy)]
struct Window {
    new: i32,
    e: i32,
    t: i32,
    n: i32,
    m: u32,
    a: u32,
    c: u32,
    reason: i32,
}
impl Window {
    fn feasible(self) -> bool {
        self.e > 0 && self.t > 0 && self.n == 12
    }
    fn ready(self) -> bool {
        self.feasible() && (1..4095).contains(&self.m) && (1..4095).contains(&self.a)
    }
}
#[derive(Default)]
struct Leg {
    life: [i32; 27],
    stats: [i32; 21],
    windows: [Window; 4],
    acc: [Option<i32>; 4],
    slots: Vec<i32>,
}
impl Leg {
    fn spent(&self) -> i32 {
        self.life[16] + self.life[18]
    }
    fn retained(&self) -> bool {
        self.life[25] < 16 && self.life[19] > 0 && self.life[26] > 16
    }
    fn visited(&self, i: usize) -> bool {
        self.life[19] > 0 && (i == 3 || self.life[19] < self.life[3] + OFFSETS[i] as i32)
    }
    fn v(&self) -> f64 {
        self.life[7] as f64 / 4096.
    }
}
#[derive(Default)]
struct Pair {
    legs: [[Leg; 2]; 8],
    pre: [Window; 8],
    bits: [Option<[f64; 13]>; 3],
    fork: [i32; 5],
    copies: [Option<[i32; 9]>; 6],
    charge: [[Option<[i32; 9]>; 3]; 2],
    acquisition: Option<i32>,
}
#[derive(Default)]
struct Table {
    columns: Vec<(String, Vec<[f64; 2]>)>,
    index: usize,
    panel: usize,
    first: bool,
}
impl Table {
    fn push(&mut self, label: impl FnOnce() -> String, value: f64, den: f64) {
        if self.first {
            self.columns.push((label(), vec![[0.; 2]; 128]));
        }
        let slot = &mut self.columns[self.index].1[self.panel];
        slot[0] += value;
        slot[1] += den;
        self.index += 1;
    }
}
fn flag(b: bool) -> i32 {
    i32::from(b)
}
// Delay label formatting until the first assignment. Missing observations
// receive zero weight only for measures explicitly marked conditional.
macro_rules! add {
    ($out:expr,$label:expr,$value:expr) => {
        add!($out, $label, $value, true, 100.)
    };
    ($out:expr,$label:expr,$value:expr,$mask:expr) => {
        add!($out, $label, $value, $mask, 100.)
    };
    ($out:expr,$label:expr,$value:expr,$mask:expr,$scale:expr) => {{
        let valid = $mask;
        $out.push(
            || $label.to_string(),
            if valid {
                ($value) as f64 * ($scale)
            } else {
                0.
            },
            if valid { 1. } else { 0. },
        );
    }};
}
fn window(out: &mut Table, w: Window, prefix: &str) {
    let alive = w.e > 0;
    let full = alive && w.n == 12;
    let ok = w.feasible();
    let sites = (1..4095).contains(&w.m);
    let actions = (1..4095).contains(&w.a);
    let strict = |x: u32| (2..=10).contains(&x.count_ones());
    for (name, test) in [
        ("dead", !alive),
        ("exhausted", alive && w.t == 0),
        ("incomplete", alive && w.t > 0 && w.n < 12),
        ("full", ok),
        ("bothSites", full && sites),
        ("bothActions", full && actions),
        ("aliveToken", alive && w.t > 0),
        ("ready", w.ready()),
        ("bothRegardless", full && sites && actions),
        ("strict", ok && strict(w.m) && strict(w.a)),
        ("decline", full && w.reason >= 2),
        ("unmixed", full && w.reason == 2),
        ("tieReturn", full && w.reason == 3),
        ("usable", full && w.reason >= 4),
        ("nondecline", full && w.reason == 1),
    ] {
        add!(out, format!("{prefix} {name}"), flag(test));
    }
    for a in 0..2 {
        for b in 0..2 {
            add!(
                out,
                format!("{prefix} sites{a}actions{b}"),
                flag(ok && flag(sites) == a && flag(actions) == b)
            );
        }
    }
    for (marker, v) in [("A", 4095 ^ w.m), ("B", w.m)] {
        let distinct = flag(v & w.c != 0) + flag(v & (4095 ^ w.c) != 0);
        for j in 0..3 {
            add!(
                out,
                format!("{prefix} {marker}commands{j}"),
                flag(full && distinct == j)
            );
        }
    }
    add!(out, format!("{prefix} tokens"), w.t, alive, 1.);
    add!(
        out,
        format!("{prefix} usableGivenDecline"),
        flag(w.reason >= 4),
        full && w.reason >= 2
    );
}
fn record(out: &mut Table, p: &Pair, k: usize) {
    out.index = 0;
    let b = p.legs[0][0].life[3];
    let old = p.legs[0][0].life[1];
    let block = (b - 1) / 64;
    add!(
        out,
        "acquisition accuracy",
        p.acquisition.unwrap() as f64 / 64.
    );
    let mut totals = [[0.; 18]; 8];
    for (i, arm) in ARMS.iter().enumerate() {
        let pre = p.pre[i];
        let initial = (0..16).contains(&pre.new);
        let ready = flag(pre.ready());
        let legs = &p.legs[i];
        window(out, pre, &format!("b {arm}"));
        add!(out, format!("strict old {arm}"), flag(initial));
        add!(out, format!("tie b {arm}"), flag(pre.new == 16));
        for j in 0..4 {
            add!(out, format!("ready block{j} {arm}"), ready, block == j);
        }
        for (j, l) in legs.iter().enumerate() {
            let r = l.life;
            let z = l.stats;
            let spent = l.spent();
            let t = r[7];
            let alive = r[8] == 0;
            let prefix = format!("{arm} {} ", BRANCH[j]);
            assert_eq!(pre.new >= 0, t >= b);
            assert_eq!(z[14..].iter().sum::<i32>(), t);
            assert_eq!(spent as usize, l.slots.len());
            assert!(z[5] >= spent && z[8] <= 4 * spent * (k % 2) as i32);
            add!(out, format!("{prefix}V"), l.v());
            for (name, x) in [
                ("end", alive),
                ("debitDeath", r[8] == 1),
                ("settlementDeath", r[8] == 2),
                ("exhausted", spent == 64),
                ("none", spent == 0),
                ("observed", r[19] > 0),
                ("retained", l.retained()),
            ] {
                add!(out, format!("{prefix}{name}"), flag(x));
            }
            for (name, x) in [
                ("bouts", t),
                ("area", r[10]),
                ("energy", r[9]),
                ("base", z[7]),
                ("fee", z[8]),
                ("pay", r[11]),
                ("spill", r[13]),
                ("loss", r[14]),
                ("debit", r[12]),
                ("spent", spent),
                ("before", z[4]),
                ("planned", z[5]),
                ("planned_before", z[6]),
                ("warm", z[14]),
                ("stable", z[15]),
                ("unmixed", z[16]),
                ("tie", z[17]),
                ("lower", z[18]),
                ("higher", z[19]),
                ("ordinary", r[20]),
                ("fromBoundary", spent - z[4]),
                ("unusedSlots", z[5] - spent),
            ] {
                add!(
                    out,
                    format!("{prefix}{name}"),
                    x,
                    true,
                    if name == "area" { 1. / 4096. } else { 1. }
                );
            }
            add!(out, format!("{prefix}stranded"), 64 - spent, !alive, 1.);
            add!(
                out,
                format!("{prefix}firstLatency"),
                r[19] - b + 1,
                r[19] > 0,
                1.
            );
            add!(
                out,
                format!("{prefix}equalRate"),
                spent as f64 / t as f64,
                true,
                1000.
            );
            out.push(
                || format!("{prefix}pooledRate"),
                1000. * spent as f64,
                t as f64,
            );
            for (q, at) in [64, 256, 1024, 4096].into_iter().enumerate() {
                let live = t > at || t == at && alive;
                assert_eq!(l.acc[q].is_some(), live);
                let acc = l.acc[q].unwrap_or(0) as f64 / 64.;
                add!(out, format!("{prefix}accuracy{at}"), acc, live);
                add!(out, format!("{prefix}aliveCorrect{at}"), acc);
            }
            for (q, o) in OFFSETS.into_iter().enumerate() {
                let w = l.windows[q];
                let new = w.new;
                let visit = l.visited(q);
                if q < 3 {
                    assert_eq!(new >= 0, t >= b + o as i32);
                }
                if q < 2 {
                    window(out, w, &format!("{prefix}{o} {arm}"));
                }
                let switch = initial && visit && new > 16;
                if q == 1 {
                    totals[i][10 + j] = flag(switch) as f64;
                    totals[i][12 + j] = flag(w.e > 0 && w.t > 0) as f64;
                }
                for (name, x) in [
                    ("switch", switch),
                    ("dead", new < 0),
                    ("tie", new == 16),
                    ("visit", visit),
                    ("visitNoShift", initial && visit && (0..=16).contains(&new)),
                    ("shiftNoVisit", initial && !visit && new > 16),
                    ("lostOld", initial && new >= 16),
                    ("old", (0..16).contains(&new)),
                ] {
                    add!(out, format!("{prefix}{name}{o}"), flag(x));
                }
            }
        }
        let [r, s] = legs;
        let z = r.stats;
        assert_eq!(z[3..5], s.stats[3..5]);
        add!(
            out,
            format!("prior readiness {arm}"),
            z[3] as f64 / (b - 1).max(1) as f64
        );
        for (j, key) in ["expiring", "refresh", "restored", "failed", "collapsed"]
            .iter()
            .enumerate()
        {
            add!(out, format!("through b {key} {arm}"), z[9 + j], true, 1.);
        }
        out.push(
            || format!("restored share {arm}"),
            100. * z[11] as f64,
            z[10] as f64,
        );
        let v = (r.v() + s.v()) / 2.;
        let end = (flag(r.life[8] == 0) + flag(s.life[8] == 0)) as f64 / 2.;
        let ret = flag(r.retained()) - flag(s.retained());
        add!(out, format!("v {arm}"), v);
        add!(out, format!("end {arm}"), end);
        add!(out, format!("retained {arm}"), ret);
        totals[i][1..7].copy_from_slice(&[ready as f64, v, r.v(), s.v(), end, ret as f64]);
        totals[i][16] = flag(r.retained()) as f64;
        totals[i][17] = flag(s.retained()) as f64;
        for (q, o) in OFFSETS.into_iter().enumerate() {
            let (x, y) = (r.windows[q].new, s.windows[q].new);
            let sc = score(pre.new, x, y, r.visited(q), s.visited(q));
            let continuous = if x >= 0 && y >= 0 {
                (x - y) as f64 / 32.
            } else {
                0.
            };
            for (key, val) in [
                ("recognition", sc as f64),
                ("positive", flag(sc == 1) as f64),
                ("negative", flag(sc == -1) as f64),
                ("continuous", continuous),
            ] {
                add!(out, format!("{key}{o} {arm}"), val);
            }
            totals[i][[9, 0, 14, 15][q]] = sc as f64;
            if q == 1 {
                totals[i][7] = flag(sc == 1) as f64;
                totals[i][8] = flag(sc == -1) as f64;
                totals[i][10] = continuous;
            }
        }
    }
    let h = totals[0];
    let a = totals[1];
    for (j, other) in ARMS.iter().enumerate().skip(1) {
        for (q, label) in [
            "recognition48",
            "readiness",
            "v",
            "v0",
            "v1",
            "end",
            "retained",
        ]
        .iter()
        .enumerate()
        {
            add!(out, format!("{label} H-{other}"), h[q] - totals[j][q]);
        }
    }
    for (label, q) in [
        ("positive48", 7),
        ("negative48", 8),
        ("switch48.1", 11),
        ("token48.0", 12),
        ("token48.1", 13),
        ("recognition12", 9),
        ("recognition256", 14),
        ("recognition4096", 15),
        ("continuous48", 10),
        ("ret0", 16),
        ("ret1", 17),
    ] {
        add!(out, format!("{label} H-A"), h[q] - a[q]);
    }
    let contrast = h[0] - a[0];
    for j in 0..2 {
        for (key, mask) in [
            ("direction", old as usize == j),
            ("price", k % 2 == j),
            ("reserve", k / 2 == j),
        ] {
            add!(out, format!("{key}{j}"), contrast, mask);
            add!(out, format!("{key}{j} lifetime"), h[2] - a[2], mask);
        }
    }
    add!(
        out,
        "direction difference",
        contrast * (1 - 2 * old) as f64 * 2.
    );
    for j in 0..4 {
        add!(
            out,
            format!("readiness difference block{j}"),
            h[1] - a[1],
            block == j
        );
    }
    add!(
        out,
        "common support H-A",
        contrast,
        p.legs[..2].iter().flatten().all(|l| l.windows[1].new >= 0)
    );
    interventions(out, p, k, [h[0], a[0]]);
    assert_eq!(out.index, out.columns.len());
    out.first = false;
}
fn interventions(out: &mut Table, p: &Pair, k: usize, actual: [f64; 2]) {
    let w = p.pre[0];
    let elig = w.feasible();
    let b = p.legs[0][0].life[3];
    for (q, epoch) in [0, 64, 256].iter().enumerate() {
        let row = p.bits[q];
        assert_eq!(row.is_some(), w.new >= 0);
        let u = row.unwrap_or_default();
        let both = elig && [7, 8, 11, 12].iter().all(|&j| u[j] > 0.);
        let gap = u[5] - u[9];
        if q == 0 {
            assert_eq!(gap, 0.);
        }
        add!(out, format!("bit {epoch}"), gap * flag(elig) as f64);
        add!(
            out,
            format!("supported bit {epoch}"),
            gap * flag(both) as f64
        );
        add!(out, format!("bit forward {epoch}"), flag(gap > 0. && elig));
        add!(out, format!("bit reverse {epoch}"), flag(gap < 0. && elig));
        add!(out, format!("both sampled {epoch}"), flag(both));
        for j in 0..2 {
            let selected = elig && u[3] == j as f64;
            let i = 6 + 4 * j;
            add!(out, format!("bit {epoch} actual{j}"), flag(selected));
            add!(
                out,
                format!("bit {epoch} supported{j}"),
                flag(selected && both)
            );
            add!(out, format!("gap {epoch} row{j}"), u[i], elig, 1.);
            add!(
                out,
                format!("tied {epoch} row{j}"),
                flag(u[i] == 0. && elig)
            );
            add!(
                out,
                format!("unseen {epoch} row{j}"),
                flag(u[i + 1] + u[i + 2] == 0. && elig)
            );
        }
    }
    let expiry = elig && p.bits[2].unwrap()[3] == 0. && matches!(w.m, 2048 | 2047);
    add!(out, "expiry at b", flag(expiry));
    for (j, branch) in BRANCH.iter().enumerate() {
        let l = &p.legs[0][j];
        let chosen = expiry && l.slots.contains(&b);
        let failed = chosen && l.life[7] == b && l.life[8] != 0;
        let restored = chosen && !failed && w.t > 1 && (w.a & 2047) != 2047;
        add!(out, format!("expiry redirected {j}"), flag(chosen));
        add!(out, format!("expiry conditional {j}"), flag(chosen), expiry);
        add!(out, format!("expiry death {j}"), flag(failed));
        add!(out, format!("expiry restored {j}"), flag(restored), chosen);
        for other in ["Y", "K", "R", "G", "D", "H1", "A"] {
            let c = &p.legs[pos(&ARMS, other)][j];
            for (key, q) in [
                ("before", 4),
                ("spent", 0),
                ("planned", 5),
                ("planned_before", 6),
                ("fee", 8),
            ] {
                let d = if q == 0 {
                    l.spent() - c.spent()
                } else {
                    l.stats[q] - c.stats[q]
                };
                add!(out, format!("{branch} {key} H-{other}"), d, true, 1.);
            }
        }
    }
    let eligible = w.ready() && w.new < 16;
    let [reason, rt, rc, ot, oc] = p.fork;
    let older = oc >= 0;
    let different = older && oc != rc;
    assert_eq!(eligible, reason == 5);
    if older {
        assert!(ot < b - 12 && oc / 4 == rc / 4);
    }
    if eligible {
        assert!(rt >= b - 12 && rt < b && rc / 8 == 1 - p.legs[0][0].life[1]);
    }
    for (i, name) in REASONS.iter().enumerate() {
        add!(out, format!("omission {name}"), flag(reason == i as i32));
    }
    add!(out, "distinct", flag(different));
    add!(out, "identical", flag(older && !different));
    add!(out, "missing older", flag(eligible && !older));
    let mut v = [0; 6];
    for (q, tag) in TAGS.iter().enumerate() {
        let prefix = usize::from(tag.starts_with('A'));
        let pre = p.pre[prefix].new;
        let available = match q {
            4 => eligible,
            5 => older,
            _ => pre >= 0,
        };
        assert_eq!(p.copies[q].is_some(), available);
        let z = p.copies[q].unwrap_or([-1; 9]);
        v[q] = score(pre, z[1], z[5], z[2] > 0, z[6] > 0);
        if q == 0 || q == 2 {
            assert_eq!(v[q] as f64, actual[prefix]);
        }
        add!(out, format!("copy {tag}"), v[q]);
        add!(
            out,
            format!("changed preference {tag}"),
            flag(available && z[0] != pre)
        );
        add!(
            out,
            format!("death {tag}"),
            flag(available && (z[1] < 0 || z[5] < 0))
        );
        add!(out, format!("conditional copy {tag}"), v[q], available);
    }
    if older && !different {
        assert_eq!(v[4], v[5]);
    }
    for (tag, mask, d) in [
        ("HA-AA", true, v[1] - v[2]),
        ("HH-AH", true, v[0] - v[3]),
        ("HH-HA", true, v[0] - v[1]),
        ("AH-AA", true, v[3] - v[2]),
        ("intact-minus", eligible, v[0] - v[4]),
        ("older-minus", older, v[5] - v[4]),
    ] {
        add!(out, tag, d * flag(mask));
        if tag.contains("minus") {
            add!(out, format!("conditional {tag}"), d, mask);
            add!(out, format!("benefited {tag}"), flag(mask && d > 0));
            add!(out, format!("harmed {tag}"), flag(mask && d < 0));
            if tag == "older-minus" {
                add!(out, format!("distinct only {tag}"), d, different);
            }
        }
    }
    let full = p.legs[0][0].windows[0].new >= 0;
    add!(out, "donor complete", flag(full));
    add!(out, "donor died mid-window", flag(w.new >= 0 && !full));
    let mut ends = [[0; 3]; 2];
    for (j, row) in ends.iter_mut().enumerate() {
        for (i, mode) in MODES.iter().enumerate() {
            let z = p.charge[j][i];
            assert_eq!(z.is_some(), full);
            let r = z.unwrap_or_default();
            if full {
                assert_eq!(r[1], w.e - r[4] + r[5] + r[7] - r[6]);
            }
            row[i] = r[1];
            add!(out, format!("{j} {mode} truncated"), flag(r[3] > 0), full);
        }
        if k.is_multiple_of(2) {
            assert_eq!(row[0], row[1]);
        }
    }
    assert_eq!(ends[0][0], p.legs[0][0].windows[0].e);
    let complete = full && ends.iter().flatten().all(|x| *x > 0);
    let [[paid, free, ordinary], [s_paid, s_free, s_ordinary]] = ends;
    for j in 0..2 {
        for (name, x) in [
            ("mapping", s_ordinary - ordinary),
            ("fee0", free - paid),
            ("action0", ordinary - free),
            ("fee1", s_free - s_paid),
            ("action1", s_ordinary - s_free),
        ] {
            add!(
                out,
                format!("energy {j} {name}"),
                x,
                complete && k % 2 == j,
                1.
            );
        }
    }
}
pub fn rebuild(data: &Path, dest: &Path, archive: &Path) -> Result {
    let mut out = Table {
        first: true,
        ..Default::default()
    };
    for start in (0..128).step_by(8) {
        let mut pairs: Vec<Pair> = (0..8192).map(|_| Pair::default()).collect();
        for name in [
            "lives", "stats", "slots", "windows", "scores", "bits", "forks", "copies", "charge",
        ] {
            let size = rows(data.join(format!("{name}-{start:03}.csv.gz")), |_, r| {
                let root = n(r[0]) - 540000 - start * 256;
                if name == "scores" && r[3] == "0" {
                    for pair in &mut pairs[root * 4..root * 4 + 4] {
                        assert!(pair.acquisition.replace(int(r[8]) + int(r[9])).is_none());
                    }
                    return;
                }
                let k = n(r[if name == "lives" { 4 } else { 1 }]);
                let p = &mut pairs[root * 4 + k % 4];
                match name {
                    "bits" => {
                        let e = pos(&["0", "64", "256"], r[2]);
                        assert!(
                            p.bits[e]
                                .replace(std::array::from_fn(|j| r[j].parse().unwrap()))
                                .is_none()
                        );
                    }
                    "forks" => {
                        p.fork = [
                            pos(&REASONS, r[2]) as i32,
                            int(r[3]),
                            int(r[4]),
                            int(r[5]),
                            int(r[6]),
                        ]
                    }
                    "copies" => assert!(
                        p.copies[pos(&TAGS, r[2])]
                            .replace(std::array::from_fn(|j| int(r[j + 3])))
                            .is_none()
                    ),
                    "charge" => assert!(
                        p.charge[n(r[2])][pos(&MODES, r[3])]
                            .replace(std::array::from_fn(|j| int(r[j + 4])))
                            .is_none()
                    ),
                    _ => {
                        let a = pos(&ARMS, r[if name == "lives" { 5 } else { 2 }]);
                        let l = &mut p.legs[a][k / 4];
                        match name {
                            "lives" => {
                                assert_eq!(l.life[7], 0);
                                l.life =
                                    std::array::from_fn(|j| if j == 5 { 0 } else { int(r[j]) });
                                l.windows[3].new = l.life[26];
                            }
                            "stats" => {
                                l.stats = std::array::from_fn(|j| if j < 3 { 0 } else { int(r[j]) })
                            }
                            "slots" => {
                                let mut t = 0;
                                for s in r[3].split_terminator('.') {
                                    t += i32::from_str_radix(s, 16).unwrap();
                                    l.slots.push(t);
                                }
                            }
                            "scores" => {
                                let j = pos(&["64", "256", "1024", "4096"], r[3]);
                                let acc = int(r[8]) + int(r[9]);
                                assert_eq!(acc, int(r[5]) + int(r[6]));
                                assert!(l.acc[j].replace(acc).is_none());
                            }
                            "windows" => {
                                let w = Window {
                                    new: int(r[4]),
                                    e: int(r[5]),
                                    t: int(r[6]),
                                    n: int(r[7]),
                                    m: r[8].parse().unwrap(),
                                    a: r[9].parse().unwrap(),
                                    c: r[10].parse().unwrap(),
                                    reason: int(r[11]),
                                };
                                if r[3] == "0" {
                                    p.pre[a] = w;
                                } else {
                                    l.windows[pos(&["12", "48", "256"], r[3])] = w;
                                }
                            }
                            _ => unreachable!(),
                        }
                    }
                }
            })?;
            match name {
                "lives" | "stats" | "slots" => assert_eq!(size, 8192 * 16),
                "forks" => assert_eq!(size, 8192),
                "windows" => assert_eq!(size, 8192 * 8 * 7),
                _ => {}
            }
        }
        for (i, p) in pairs.iter().enumerate() {
            let donor = p.legs[5][0].life[6] as usize - 540000 - start * 256;
            let source = &pairs[4 * donor + i % 4].legs[0][1];
            for y in &p.legs[5] {
                assert_eq!(y.life[6], source.life[0]);
                assert_eq!(y.stats[5], source.spent());
                assert_eq!(
                    y.stats[6] as usize,
                    source.slots.partition_point(|&t| t < y.life[3])
                );
                assert_eq!(
                    y.slots,
                    source.slots[..source.slots.partition_point(|&t| t <= y.life[7])]
                );
            }
            out.panel = start + i / 1024;
            record(&mut out, p, i % 4);
        }
    }
    let mut f = output(&dest.join("panels.csv"))?;
    writeln!(f, "measure,panel,numerator,denominator")?;
    let mut summary = output(&dest.join("intervals.csv"))?;
    writeln!(
        summary,
        "measure,estimate,low,high,numerator,denominator,panels"
    )?;
    let draws = stats::Draws::new(17);
    let mut published = std::collections::HashMap::new();
    rows(archive.join("intervals.csv"), |_, r| {
        published.insert(
            r[0].to_string(),
            [1, 2, 3].map(|j| r[j].parse::<f64>().unwrap()),
        );
    })?;
    let mut lookup = std::collections::HashMap::new();
    for (label, panels) in &out.columns {
        let mut a = [0.; 128];
        let mut b = [0.; 128];
        for (i, &[n, d]) in panels.iter().enumerate() {
            writeln!(f, "{label},{i},{n:?},{d:?}")?;
            a[i] = n;
            b[i] = d;
        }
        let got = draws.ratio(&a, &b);
        let [x, l, h] = got;
        stats::compare(
            got,
            published
                .remove(label)
                .unwrap_or_else(|| panic!("Unexpected label {label}")),
            label,
        );
        lookup.insert(label, panels);
        writeln!(
            summary,
            "{label},{x},{l},{h},{},{},{}",
            a.iter().sum::<f64>(),
            b.iter().sum::<f64>(),
            b.iter().filter(|&&x| x > 0.).count()
        )?;
    }
    f.flush()?;
    summary.flush()?;
    assert!(published.is_empty());
    let count = rows(archive.join("panels.csv"), |_, r| {
        let got = lookup[&r[0].to_owned()][n(r[1])];
        for j in 0..2 {
            let v = r[2 + j].parse::<f64>().unwrap();
            assert!(
                (got[j] - v).abs() < 1e-8,
                "{} {} {} vs {v}",
                r[0],
                r[1],
                got[j]
            );
        }
    })?;
    assert_eq!(count, 128 * out.columns.len());
    println!(
        "Stage 17 matched {count} raw panel contributions and {} intervals.",
        out.columns.len()
    );
    Ok(())
}
