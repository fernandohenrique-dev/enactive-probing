//! Paired panel analysis from archived assay, visit and life records.
use super::*;
use std::collections::{BTreeMap, HashMap, HashSet};
type Metrics = BTreeMap<String, (f64, f64)>;
fn add(m: &mut Metrics, key: &str, num: f64, den: f64) {
    let e = m.entry(key.into()).or_default();
    e.0 += num;
    e.1 += den;
}
#[derive(Default, Clone, Copy)]
struct Point {
    new: i32,
    visit: usize,
    energy: usize,
    correct: usize,
    feedback: usize,
    redirects: usize,
    cost: usize,
}
#[derive(Default, Clone, Copy)]
struct Life18 {
    start: usize,
    tokens: usize,
    bouts: usize,
    death: usize,
    window: [usize; 3],
    points: [Option<Point>; 5],
}
struct Setting {
    old: usize,
    polarity: usize,
    b: usize,
    lives: [[[Life18; 2]; 10]; 2],
}
fn outcome(l: &[Life18; 2], j: usize) -> f64 {
    let a = l[0].points[j].unwrap();
    let b = l[1].points[j].unwrap();
    if l[0].points[0].unwrap().new < 0
        || l[0].points[0].unwrap().new >= 16
        || a.energy == 0
        || b.energy == 0
    {
        return 0.;
    }
    if a.new > 16 && a.visit > 0 && b.new < 16 {
        100.
    } else if b.new > 16 && b.visit > 0 && a.new < 16 {
        -100.
    } else {
        0.
    }
}
fn metrics(l: &[Life18; 2]) -> [f64; 8] {
    let a = l[0].points[2].unwrap();
    let b = l[1].points[2].unwrap();
    let initial = l[1].points[0].unwrap().new;
    let yes = |v| if v { 100. } else { 0. };
    let score = outcome(l, 2);
    [
        score,
        yes(score > 0.),
        yes((0..16).contains(&initial) && b.new > 16 && b.visit > 0),
        yes(a.energy > 0),
        yes(b.energy > 0),
        l[0].bouts as f64 * 100. / 4096.,
        l[1].bouts as f64 * 100. / 4096.,
        yes(b.energy == 0),
    ]
}
pub fn analyze(dir: &Path, dest: &Path) -> Result {
    fs::create_dir(dest)?;
    let mut panels: Vec<Metrics> = Vec::new();
    for i in 0..128 {
        let path = |name: &str| {
            let raw = dir.join(format!("{i:03}-{name}.csv"));
            if raw.exists() {
                raw
            } else {
                raw.with_extension("csv.gz")
            }
        };
        let mut data: HashMap<(usize, usize), Setting> = HashMap::new();
        let mut seen = HashSet::new();
        let count = rows(path("lives"), |_, r| {
            let (root, k, x, arm) = (n(r[0]), n(r[4]), n(r[5]), n(r[6]));
            assert!(
                (640000 + i * 256..640000 + (i + 1) * 256).contains(&root)
                    && k < 8
                    && x < 2
                    && arm < 10
            );
            assert!(seen.insert((root, k, x, arm)));
            let s = data.entry((root, k % 4)).or_insert_with(|| Setting {
                old: n(r[1]),
                polarity: n(r[2]),
                b: n(r[3]),
                lives: Default::default(),
            });
            let l = &mut s.lives[x][arm][k / 4];
            l.start = n(r[7]);
            l.tokens = n(r[8]);
            l.bouts = n(r[9]);
            l.death = n(r[11]);
            l.window = [n(r[12]), n(r[13]), n(r[14])];
        })?;
        assert_eq!((count, data.len()), (40960, 1024));
        rows(path("assays"), |_, r| {
            let k = n(r[1]);
            let s = data.get_mut(&(n(r[0]), k % 4)).unwrap();
            let j = [s.b, s.b + 12, s.b + 48, s.b + 256, 4097]
                .iter()
                .position(|t| *t == n(r[4]))
                .unwrap();
            let l = &mut s.lives[n(r[2])][n(r[3])][k / 4];
            let pt = Point {
                new: int(r[5]),
                visit: n(r[6]),
                energy: n(r[7]),
                redirects: n(r[8]),
                feedback: n(r[9]),
                correct: n(r[10]),
                cost: n(r[11]),
            };
            assert_eq!(pt.energy > 0, pt.new >= 0);
            assert!(pt.visit == 0 || (s.b..n(r[4])).contains(&pt.visit));
            assert!(l.points[j].replace(pt).is_none());
        })?;
        let mut m = Metrics::new();
        let mut assigned: Vec<_> = data.keys().copied().collect();
        assigned.sort_unstable();
        for &(root, k) in &assigned {
            let s = &data[&(root, k)];
            let mut cross = [[0.; 8]; 2];
            let mut specific = cross;
            for x in 0..2 {
                let arms = &s.lives[x];
                let values = arms.map(|l| metrics(&l));
                let label = ["A", "H"][x];
                for (a, lives) in arms.iter().enumerate() {
                    assert_eq!(
                        lives[0].points[0].unwrap().new,
                        lives[1].points[0].unwrap().new
                    );
                    for j in 0..if a < 4 { 5 } else { 3 } {
                        add(
                            &mut m,
                            &format!("score/{label}/{a}/{j}"),
                            outcome(lives, j),
                            1.,
                        );
                    }
                    for (world, l) in lives.iter().enumerate() {
                        add(
                            &mut m,
                            &format!("collapse/{label}/{a}/{world}"),
                            100. * f64::from(l.death != 0),
                            1.,
                        );
                        let pt = l.points[2].unwrap();
                        for (key, v) in [
                            ("visits", pt.feedback),
                            ("redirects", pt.redirects),
                            ("cost", pt.cost),
                            ("window_bouts", l.window[0]),
                            ("window_cost", l.window[1]),
                            ("window_redirects", l.window[2]),
                        ] {
                            add(&mut m, &format!("{key}/{label}/{a}/{world}"), v as f64, 1.);
                        }
                        add(
                            &mut m,
                            &format!("correct per observation/{label}/{a}/{world}"),
                            100. * pt.correct as f64,
                            pt.feedback as f64,
                        );
                        add(
                            &mut m,
                            &format!("alive and correct fraction/{label}/{a}/{world}"),
                            if pt.energy > 0 && pt.feedback > 0 {
                                100. * pt.correct as f64 / pt.feedback as f64
                            } else {
                                0.
                            },
                            1.,
                        );
                        add(
                            &mut m,
                            &format!("correct surviving observations/{label}/{a}/{world}"),
                            if pt.energy > 0 {
                                100. * pt.correct as f64
                            } else {
                                0.
                            },
                            if pt.energy > 0 {
                                pt.feedback as f64
                            } else {
                                0.
                            },
                        );
                    }
                }
                for j in 0..8 {
                    cross[x][j] = values[1][j] - values[0][j];
                    specific[x][j] = values[3][j] - values[2][j];
                }
                let score = |a: usize| values[a][0];
                let g = score(2) - score(0);
                let f = specific[x][0];
                assert_eq!(f + g, score(3) - score(0));
                let input = score(4) - score(0);
                let table = score(5) - score(0);
                assert_eq!(input + score(1) - score(4), table + score(1) - score(5));
                let both = s.lives.iter().all(|a| a[0][0].start > 0);
                let floor = score(7) - score(6);
                let orig = &arms[0][0];
                let limited = &arms[6][0];
                let reserve_bin = |e| [32, 64, 128].partition_point(|v| *v < e);
                let tokens_bin = |n| usize::from(n > 0) + usize::from(n > 16);
                for (name, v) in [
                    ("C", cross[x][0]),
                    ("F", f),
                    ("G", g),
                    ("C minus F plus G", cross[x][0] - (f + g)),
                    ("input first", input),
                    ("input second", score(1) - score(5)),
                    ("table first", table),
                    ("table second", score(1) - score(4)),
                    ("interaction", score(1) - score(5) - score(4) + score(0)),
                    ("floor gain", floor),
                    (
                        "both alive original contribution",
                        if both { cross[x][0] } else { 0. },
                    ),
                    (
                        "reserve reduction units",
                        (orig.start - limited.start) as f64,
                    ),
                    (
                        "token reduction units",
                        (orig.tokens - limited.tokens) as f64,
                    ),
                    (
                        "reserve bin changed",
                        100. * f64::from(reserve_bin(orig.start) != reserve_bin(limited.start)),
                    ),
                    (
                        "tokens bin changed",
                        100. * f64::from(tokens_bin(orig.tokens) != tokens_bin(limited.tokens)),
                    ),
                    ("floor loss", cross[x][0] - floor),
                    (
                        "both alive floor contribution",
                        if both { floor } else { 0. },
                    ),
                    ("early gain", score(8) - score(0)),
                    ("delayed gain", score(9) - score(0)),
                    ("early minus delayed", score(8) - score(9)),
                    (
                        "resource reduction",
                        100. * f64::from(
                            orig.start != limited.start || orig.tokens != limited.tokens,
                        ),
                    ),
                    ("both alive", 100. * f64::from(both)),
                ] {
                    add(&mut m, name, v, 1.);
                    add(&mut m, &format!("{name}/{label}"), v, 1.);
                }
            }
            for (family, arr) in [("C", cross), ("F", specific)] {
                let v = (arr[0][0] + arr[1][0]) / 2.;
                for (name, group) in [
                    ("direction", s.old),
                    ("polarity", s.polarity),
                    ("price", k % 2),
                    ("reserve", k / 2),
                    ("boundary quartile", (s.b - 1) / 64),
                ] {
                    add(&mut m, &format!("{family}/{name}/{group}"), v, 1.);
                }
                for (j, label) in [
                    "score",
                    "positive",
                    "false sham",
                    "survival reversal",
                    "survival sham",
                    "lifetime reversal",
                    "lifetime sham",
                    "death sham",
                ]
                .iter()
                .enumerate()
                {
                    add(
                        &mut m,
                        &format!("{family}/{label}"),
                        (arr[0][j] + arr[1][j]) / 2.,
                        1.,
                    );
                }
            }
            add(
                &mut m,
                "HA minus AA",
                outcome(&s.lives[1][1], 2) - outcome(&s.lives[0][0], 2),
                1.,
            );
            add(
                &mut m,
                "AH minus HH",
                outcome(&s.lives[0][1], 2) - outcome(&s.lives[1][0], 2),
                1.,
            );
        }
        for fam in ["C", "F"] {
            let d = |i| {
                let (a, b) = m[&format!("{fam}/direction/{i}")];
                a / b
            };
            let v = d(0) - d(1);
            add(&mut m, &format!("{fam}/direction difference"), v, 1.);
        }
        diagnostics(&data, &mut m, path("first"), path("late"), path("behavior"))?;
        panels.push(m);
        eprintln!("Analyzed panel {i}");
    }
    let mut outfile = output(&dest.join("intervals.csv"))?;
    let mut panel_file = output(&dest.join("panels.csv"))?;
    writeln!(outfile, "measure,estimate,lower,upper")?;
    writeln!(panel_file, "measure,panel,numerator,denominator")?;
    let keys: std::collections::BTreeSet<_> = panels.iter().flat_map(|m| m.keys()).collect();
    let draws = stats::Draws::new(18);
    for key in keys {
        let mut a = [0.; 128];
        let mut b = a;
        for (i, m) in panels.iter().enumerate() {
            (a[i], b[i]) = m.get(key).copied().unwrap_or_default();
            writeln!(panel_file, "{key},{i},{},{}", a[i], b[i])?;
        }
        let [e, l, h] = draws.ratio(&a, &b);
        writeln!(outfile, "{key},{e},{l},{h}")?;
    }
    panel_file.flush()?;
    outfile.flush()?;
    Ok(())
}

fn diagnostics(
    data: &HashMap<(usize, usize), Setting>,
    m: &mut Metrics,
    first: PathBuf,
    late: PathBuf,
    behavior: PathBuf,
) -> Result {
    let mut events = HashMap::new();
    rows(first, |_, r| {
        let (root, k, x, a) = (n(r[0]), n(r[1]), n(r[2]), n(r[3]));
        let s = &data[&(root, k % 4)];
        let expired = n(r[8]);
        assert_ne!(r[12], r[26]);
        assert_eq!(expired, usize::from(n(r[4]) >= s.b + 11));
        let observed = |a: usize| n(r[7]) > 2 + a * 4 * (k % 2);
        for (policy, idx) in [("original", 12), ("other", 26)] {
            let action = n(r[idx]);
            add(
                m,
                &format!("first details/{x}/{a}/{}/{policy}/new marker", k / 4),
                100. * f64::from((n(r[6]) ^ action) != s.old),
                1.,
            );
            add(
                m,
                &format!("first details/{x}/{a}/{}/{policy}/feedback", k / 4),
                100. * f64::from(observed(action)),
                1.,
            );
        }
        let flags = [
            r[10] != r[17],
            r[12] != r[19],
            r[24] != r[31],
            r[26] != r[33],
            r[19] != r[33],
            expired == 1,
        ];
        assert!(
            events
                .insert((root, k, x, a), (n(r[4]) - s.b, flags))
                .is_none()
        );
    })?;
    let mut later: HashMap<_, [usize; 4]> = HashMap::new();
    rows(late, |_, r| {
        let e = later
            .entry((n(r[0]), n(r[1]), n(r[2]), n(r[3])))
            .or_default();
        e[0] += 1;
        e[1] += usize::from(r[5] != r[6]);
        e[2] += usize::from(r[5] != r[6] && r[7] != r[8]);
        e[3] += usize::from(r[5] != r[6] && (r[5] != r[7] || r[6] != r[8]));
    })?;
    for (&(root, k), s) in data {
        for x in 0..2 {
            for arm in 1..6 {
                for world in 0..2 {
                    let key = (root, k + 4 * world, x, arm);
                    let p = format!("first/{x}/{arm}/{world}");
                    let l = &s.lives[x][0][world];
                    let event = events.get(&key);
                    let offset = event.map(|e| e.0);
                    for (name, yes) in [
                        ("occurred", event.is_some()),
                        ("dead prefix", l.start == 0),
                        (
                            "terminal before disagreement",
                            event.is_none() && l.start > 0 && l.death > 0 && l.bouts < s.b + 48,
                        ),
                        (
                            "alive without disagreement",
                            event.is_none() && l.points[2].unwrap().energy > 0,
                        ),
                    ] {
                        add(m, &format!("{p}/{name}"), 100. * f64::from(yes), 1.);
                    }
                    for (j, name) in [
                        "original bit flip",
                        "original action flip",
                        "other bit flip",
                        "other action flip",
                        "persists restricted",
                        "expired",
                    ]
                    .iter()
                    .enumerate()
                    {
                        let count = 100. * f64::from(event.is_some_and(|e| e.1[j]));
                        add(m, &format!("{p}/{name}"), count, 1.);
                        add(
                            m,
                            &format!("{p}/{name} conditional"),
                            count,
                            f64::from(event.is_some()),
                        );
                    }
                    if event.is_none() {
                        let other = &s.lives[x][arm][world];
                        let baseline = l.points[2].unwrap();
                        let alternative = other.points[2].unwrap();
                        assert_eq!(
                            (baseline.energy, baseline.new, baseline.visit),
                            (alternative.energy, alternative.new, alternative.visit)
                        );
                    }
                    let bucket = match offset {
                        Some(0..12) => 0,
                        Some(_) => 1,
                        None if l.points[2].unwrap().energy > 0 => 2,
                        None => 3,
                    };
                    for i in 0..4 {
                        add(
                            m,
                            &format!("{p}/score contribution/{i}"),
                            if i == bucket {
                                outcome(&s.lives[x][arm], 2) - outcome(&s.lives[x][0], 2)
                            } else {
                                0.
                            },
                            1.,
                        );
                    }
                    let cnt = later.get(&key).copied().unwrap_or_default();
                    let p = format!("late/{x}/{arm}/{world}");
                    for (j, name) in ["available", "disagree", "persists", "sensitive"]
                        .iter()
                        .enumerate()
                    {
                        add(
                            m,
                            &format!("{p}/{name} assigned"),
                            100. * f64::from(cnt[j] > 0),
                            1.,
                        );
                        add(
                            m,
                            &format!("{p}/{name} snapshots"),
                            100. * cnt[j] as f64,
                            cnt[0] as f64,
                        );
                    }
                    add(
                        m,
                        &format!("{p}/unavailable"),
                        100. * f64::from(cnt[0] == 0),
                        1.,
                    );
                }
            }
        }
    }
    // Aggregate snapshot counts by integer keys before formatting measure names.
    let mut counts: HashMap<(usize, usize, usize, usize, usize), [usize; 5]> = HashMap::new();
    let mut any = HashSet::new();
    let mut available = HashSet::new();
    rows(behavior, |_, r| {
        let (root, k, x, t, b, tokens) = (n(r[0]), n(r[1]), n(r[2]), n(r[3]), n(r[4]), n(r[5]));
        let direction = data[&(root, k)].old;
        let boundary = usize::from(t == b);
        available.insert((root, k, x, boundary));
        let read = |i: usize| {
            let p = 6 + 7 * i;
            (
                int(r[p + 2]),
                n(r[p + 3]),
                r[p + 4] != "0" && r[p + 5] != "0",
            )
        };
        let policy = [0, 1, 2, 3].map(read);
        for (pair, (i, j)) in [(0, 1), (0, 2), (0, 3), (2, 3)].into_iter().enumerate() {
            let (a, b) = (policy[i], policy[j]);
            if a.1 != b.1 {
                any.insert((root, k, x, boundary, pair));
            }
            for strata in [
                0,
                1 + usize::from(a.2 && b.2),
                3 + usize::from(a.0 == 0 || b.0 == 0),
                5 + usize::from(tokens > 0) + usize::from(tokens > 16),
            ] {
                let v = counts
                    .entry((direction, x, boundary, pair, strata))
                    .or_default();
                for (slot, inc) in v.iter_mut().zip([
                    1,
                    usize::from(a.0 != b.0),
                    usize::from(a.1 != b.1),
                    usize::from(a.1 < b.1),
                    usize::from(a.1 > b.1),
                ]) {
                    *slot += inc;
                }
            }
        }
    })?;
    for ((d, x, b, pair, strata), v) in &counts {
        for (i, name) in [
            "raw",
            "effective",
            "follow to redirect",
            "redirect to follow",
        ]
        .iter()
        .enumerate()
        {
            add(
                m,
                &format!("replacement/{d}/{x}/{b}/{pair}/{strata}/{name}"),
                100. * v[i + 1] as f64,
                v[0] as f64,
            );
        }
    }
    for (&(root, k), s) in data {
        for x in 0..2 {
            for b in 0..2 {
                let p = format!("replacement/{}/{x}/{b}", s.old);
                add(
                    m,
                    &format!("{p}/available assignments"),
                    100. * f64::from(available.contains(&(root, k, x, b))),
                    1.,
                );
                for pair in 0..4 {
                    add(
                        m,
                        &format!("{p}/{pair}/any assigned"),
                        100. * f64::from(any.contains(&(root, k, x, b, pair))),
                        1.,
                    );
                }
            }
        }
    }
    for d in 0..2 {
        for x in 0..2 {
            for b in 0..2 {
                let get = |pair| counts.get(&(d, x, b, pair, 0)).copied().unwrap_or_default();
                let (a, c) = (get(1), get(2));
                assert_eq!(a[0], c[0]);
                add(
                    m,
                    &format!("replacement/{d}/{x}/{b}/cross minus same disagreement"),
                    100. * (c[2] as f64 - a[2] as f64),
                    a[0] as f64,
                );
            }
        }
    }
    Ok(())
}
