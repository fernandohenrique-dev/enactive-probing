//! Recover matched decision contrasts in Stages 15 and 16 from the raw
//! fork records and 12-bout ledgers. A failed or unavailable decision
//! contributes zero to assigned effects and never enters a matched group.
mod details;
use super::*;
use late::{Panels, base, files};
use std::collections::HashMap;
type Group = [usize; 6];
#[derive(Clone, Default)]
struct Decision {
    extra: details::Extra,
    live: bool,
    eligible: bool,
    k: usize,
    p: usize,
    old: usize,
    offset: usize,
    e: usize,
    budget: usize,
    tokens: usize,
    seen: usize,
    code: usize,
    d: f64,
    delta: f64,
    memory: f64,
    cap: bool,
    n: usize,
    probs: [f64; 3],
    act: [bool; 3],
    sampled: bool,
    mixed: bool,
    q: f64,
    rotation: f64,
    values: [f64; 9],
    pattern: i32,
}
impl Decision {
    fn group(&self, exact: bool) -> Group {
        [
            self.p,
            self.k,
            self.offset,
            self.e,
            self.seen,
            if exact { self.tokens } else { self.budget },
        ]
    }
}
fn index(r: &[&str], start: usize) -> usize {
    ((n(r[0]) - start) * 8 + n(r[1])) * 2
        + match r[2] {
            "12" => 0,
            "48" => 1,
            _ => panic!(),
        }
}
fn margin(n: i32, subset: i32, total: i32, price: i32) -> usize {
    (1 + (12 * subset - n * total - price * n * (12 - n)).signum()) as usize
}
// Enumerate indices, preserving multiplicity of equal outcomes.
fn distribution(pos: usize, neg: usize, n: usize, price: i32) -> [f64; 3] {
    let mut counts = [0.; 3];
    let mut total = 0.;
    for mask in 0..4096u32 {
        if mask.count_ones() != n as u32 {
            continue;
        }
        let a = (mask & ((1 << pos) - 1)).count_ones() as i32;
        let b = ((mask >> pos) & ((1 << neg) - 1)).count_ones() as i32;
        counts[margin(
            n as i32,
            12 * (a - b),
            12 * (pos as i32 - neg as i32),
            price,
        )] += 1.;
        total += 1.;
    }
    counts.map(|v| v / total)
}
fn add(m: &mut Panels, key: &str, p: usize, v: f64) {
    if let Some(col) = m.get_mut(key) {
        col[p] += v;
    } else {
        let mut col = [0.; 128];
        col[p] = v;
        m.insert(key.into(), col);
    }
}
fn matched(stage: usize, a: &mut [Decision], m: &mut Panels) {
    let configurations = if stage == 15 { 5 } else { 4 };
    for j in 0..configurations {
        let selected = |x: &Decision| {
            if stage == 15 {
                x.eligible
                    && match j {
                        2 => !x.cap,
                        3 | 4 => x.old == j - 3,
                        _ => true,
                    }
            } else {
                x.mixed && (j != 2 || !x.cap)
            }
        };
        let value = |x: &Decision| {
            if stage == 15 {
                x.d
            } else if j == 3 {
                x.d - x.rotation
            } else {
                x.d - x.q
            }
        };
        let mut groups = HashMap::<Group, (f64, usize, usize, Option<f64>, bool)>::new();
        for x in a.iter().filter(|x| selected(x)) {
            let g = groups.entry(x.group(j == 1)).or_default();
            g.0 += value(x);
            g.1 += 1;
            g.2 |= 1 << x.code;
            let first = *g.3.get_or_insert(value(x));
            g.4 |= (first - value(x)).abs() > 1e-12;
        }
        for x in a.iter_mut().filter(|x| selected(x)) {
            let (sum, size, mask, _, varies) = groups[&x.group(j == 1)];
            let gain = (value(x) - sum / size as f64) * x.delta;
            if stage == 15 {
                x.extra.gains[j] = Some(gain);
                let key = ["Primary", "Exact tokens", "No cap", "A→B", "B→A"][j];
                add(m, key, x.p, gain / if j < 3 { 4096. } else { 2048. });
                if j == 0 {
                    x.values[0] = gain;
                    x.extra.p = sum / size as f64;
                    for (l, h, label) in [
                        (0, 1, "Decline→Stable"),
                        (0, 2, "Decline→Recovery"),
                        (1, 2, "Stable→Recovery"),
                    ] {
                        if (x.code == l || x.code == h)
                            && mask & (1 << l) != 0
                            && mask & (1 << h) != 0
                        {
                            x.extra.support[l + h - 1] = true;
                            add(m, &format!("{label} count"), x.p, 1.);
                            add(
                                m,
                                &format!("{label} disagreements"),
                                x.p,
                                f64::from(x.act[l] != x.act[h]),
                            );
                        }
                    }
                }
            } else {
                x.extra.support[j] = varies;
                x.values[[4, 7, 8, 6][j]] = if varies { gain } else { 0. };
            }
        }
    }
}
fn ratios(m: &mut Panels, name: &str, p: usize, v: f64) {
    add(m, &format!("{name} n"), p, 1.);
    add(m, &format!("{name} sum"), p, v);
}
fn attribution(m: &mut Panels, x: &Decision) {
    if !(x.k < 4 && x.offset == 12 && matches!(x.pattern, 10 | 12)) {
        return;
    }
    let cls = format!("{:04b}", x.pattern);
    let target = if x.pattern == 10 { 0 } else { 2 };
    let correct = if x.code == target {
        100.
    } else if x.code == 1 {
        50.
    } else {
        0.
    };
    let expected = 100. * x.probs[target] + 50. * x.probs[1];
    for (label, include) in [
        ("All", true),
        ("Free", x.k.is_multiple_of(2)),
        ("Paid", x.k % 2 == 1),
        ("A→B", x.old == 0),
        ("B→A", x.old == 1),
        ("Two each", (2..=10).contains(&x.n)),
    ] {
        if include {
            ratios(m, &format!("{label} {cls}"), x.p, correct);
            ratios(m, &format!("{label} {cls} shuffled"), x.p, expected);
        }
    }
    add(
        m,
        "Signed per 100 prefixes",
        x.p,
        (2. * correct - 100.) / 1024.,
    );
    if x.mixed && x.sampled {
        ratios(
            m,
            &format!("{cls} disagreement"),
            x.p,
            100. * f64::from(x.act[0] != x.act[2]),
        );
    }
    for (i, name) in ["gain", "net", "memory"].iter().enumerate() {
        ratios(m, &format!("{cls} conditional {name}"), x.p, x.values[i]);
        add(
            m,
            &format!("{cls} assigned {name}"),
            x.p,
            x.values[i] / 1024.,
        );
    }
    add(m, "Clean gain", x.p, x.values[0] / 1024.);
}
pub fn rebuild(
    stage: usize,
    data: &Path,
    m: &mut Panels,
    assignment: &[Option<(usize, usize, usize)>],
    out: &Path,
) -> Result {
    let mut table = vec![[(0., false); 144]; 128];
    rows(data.join("tables.csv.gz"), |_, r| {
        if r[1] == if stage == 15 { "T" } else { "A" } && r[2] == "256" {
            table[n(r[0])][n(r[3])] = (
                r[5].parse::<f64>().unwrap() - r[4].parse::<f64>().unwrap(),
                n(r[6]) > 0 && n(r[7]) > 0,
            );
        }
    })?;
    let mut dist = HashMap::new();
    let mut breakdown = std::collections::BTreeMap::new();
    let mut export = details::Export::new(stage, data, out)?;
    if stage == 15 {
        m.remove("Primary");
    }
    for (shard, file) in files(data, stage, "forks").into_iter().enumerate() {
        let start = base(stage) + shard * 8192;
        let mut a = vec![Decision::default(); 8192 * 16];
        assert_eq!(
            rows(file, |_, r| {
                let i = index(r, start);
                let root = n(r[0]) - base(stage);
                let p = root / 256;
                let eligible = r[3] == "0";
                let state = if r[3] == "1" {
                    assert_eq!(r[9], "-1");
                    0
                } else {
                    n(r[9])
                };
                let code = state / 3 % 3;
                let mut x = Decision {
                    old: assignment[root].unwrap().0,
                    k: n(r[1]),
                    p,
                    offset: n(r[2]),
                    e: n(r[4]),
                    tokens: n(r[5]),
                    budget: state % 3,
                    seen: usize::from(int(r[6]) >= 8),
                    code,
                    live: r[3] != "1",
                    eligible,
                    d: int(r[10]) as f64,
                    delta: (int(r[12]) - int(r[11])) as f64 * 100. / 256.,
                    memory: (int(r[12]) - int(r[13])) as f64 * 100. / 256.,
                    ..Default::default()
                };
                assert_eq!(r[15], r[16]);
                if eligible {
                    let q = [0, 1, 2].map(|j| table[p][state - code * 3 + j * 3]);
                    x.act = q.map(|(gap, _)| gap > 0.);
                    x.sampled = q[0].1 && q[2].1;
                    assert_eq!(x.act[code], x.d == 1.);
                } else {
                    assert_eq!(x.d, 0.);
                }
                assert_eq!(a[i].offset, 0);
                a[i] = x;
            })?,
            a.len()
        );
        let mut pay = [0; 12];
        let mut red = [false; 12];
        let mut before = 0;
        let mut previous = 0;
        let mut idx = 0;
        let mut completed = vec![false; a.len()];
        rows(files(data, stage, "ledger")[shard].clone(), |i, r| {
            let t = i % 12;
            let cur = index(r, start);
            let x = &mut a[cur];
            x.extra.event(t, r);
            if t == 0 {
                idx = cur;
                before = int(r[4]);
                previous = before;
            }
            assert_eq!(cur, idx);
            assert_eq!(previous, int(r[4]));
            assert_eq!(
                n(r[3]) + 12,
                assignment[n(r[0]) - base(stage)].unwrap().2 + x.offset + t
            );
            assert_eq!(n(r[17]), if x.k < 4 { 1 - x.old } else { x.old });
            let price = 4 * (x.k % 2) as i32;
            assert_eq!(int(r[6]), 2);
            assert_eq!(int(r[7]), int(r[10]) * price);
            assert_eq!(
                int(r[8]),
                if int(r[16]) > int(r[15]) {
                    int(r[14])
                } else {
                    0
                }
            );
            let raw = previous - 2 - int(r[7]) + int(r[8]);
            assert_eq!(int(r[9]), (raw - 256).max(0));
            previous = int(r[5]);
            assert_eq!(raw.min(256), previous);
            x.cap |= int(r[4]) == 256 || previous == 256;
            pay[t] = int(r[8]);
            red[t] = r[10] == "1";
            if t != 11 {
                return;
            }
            assert!(!std::mem::replace(&mut completed[cur], true));
            assert_eq!(previous as usize, x.e);
            let delta = previous - before;
            if stage == 15 {
                assert_eq!(x.code, usize::from(delta > -12) + usize::from(delta >= 12));
                return;
            }
            x.n = red.iter().filter(|&&v| v).count();
            let code = |offset: usize| {
                if delta > -12 {
                    return 1;
                }
                let sum = (0..12)
                    .filter(|&j| red[j])
                    .map(|j| pay[(j + offset) % 12])
                    .sum();
                margin(x.n as i32, sum, pay.iter().sum(), price)
            };
            assert_eq!(x.code, code(0));
            x.extra.rotate = code(6);
            let mixed = delta <= -12 && (1..12).contains(&x.n);
            x.probs = if mixed {
                let pos = pay.iter().filter(|&&v| v > 0).count();
                let neg = pay.iter().filter(|&&v| v < 0).count();
                *dist
                    .entry((pos, neg, x.n, price))
                    .or_insert_with(|| distribution(pos, neg, x.n, price))
            } else {
                [0., 1., 0.]
            };
            if x.eligible {
                x.mixed = mixed;
                x.q = (0..3).filter(|&j| x.act[j]).map(|j| x.probs[j]).sum();
                x.rotation = f64::from(x.act[code(6)]);
                x.values[0] = (x.d - x.q) * x.delta;
                x.values[3] = 100. * (x.d - x.q);
                x.values[5] = (x.d - x.rotation) * x.delta;
            }
        })?;
        for (x, seen) in a.iter_mut().zip(completed) {
            assert_eq!(seen, if stage == 15 { x.eligible } else { x.live });
            x.values[1] = x.d * x.delta;
            x.values[2] = x.d * x.memory;
        }
        if stage == 16 {
            let count = rows(files(data, stage, "copies")[shard].clone(), |_, r| {
                let k = n(r[1]);
                let x = &mut a[((n(r[0]) - start) * 8 + k) * 2];
                let energy = int(r[4]);
                if r[3] != "0" {
                    return;
                }
                let ends = [7, 15, 23, 31, 39, 47].map(|i| {
                    let e = int(r[i]);
                    assert_eq!(
                        e,
                        energy - int(r[i + 3]) + int(r[i + 4]) - int(r[i + 5]) + int(r[i + 6])
                    );
                    assert_eq!(e == 0, int(r[i + 2]) != 0);
                    e
                });
                if r[2] != "0" {
                    return;
                }
                let factual = [ends[0], ends[1], ends[3], ends[4]];
                if factual.contains(&0) {
                    return;
                }
                x.pattern = factual
                    .into_iter()
                    .fold(0, |v, e| 2 * v + i32::from(e - energy <= -12));
                if matches!(x.pattern, 10 | 12) {
                    let response = match (x.n, x.code) {
                        (0, _) => "only ordinary",
                        (12, _) => "only redirected",
                        (_, 0) => "redirects lower",
                        (_, 1) => "tied",
                        _ => "ordinary lower",
                    };
                    let [wr, ws] = [2, 5].map(|j| usize::from(ends[j] - energy <= -12));
                    *breakdown
                        .entry(format!(
                            "{:04b},{},{wr},{ws},{response}",
                            x.pattern,
                            4 * (k % 2)
                        ))
                        .or_insert(0) += 1;
                }
            })?;
            assert_eq!(count, 8192 * 8);
        }
        matched(stage, &mut a, m);
        export.shard(stage, data, shard, &a, assignment)?;
        for x in &a {
            if stage == 16 {
                attribution(m, x);
            }
            let branch = if x.k < 4 { "Reversal" } else { "Sham" };
            let time = if x.offset == 12 { "b+12" } else { "b+48" };
            let extra = format!("{branch} {time}");
            let groups = if stage == 15 {
                vec![
                    ("All", 4096.),
                    (branch, 2048.),
                    (time, 2048.),
                    (&extra, 1024.),
                ]
            } else {
                vec![
                    ("All", 4096.),
                    (branch, 2048.),
                    (time, 2048.),
                    (
                        if x.k.is_multiple_of(2) {
                            "Free"
                        } else {
                            "Paid"
                        },
                        2048.,
                    ),
                    (if x.old == 0 { "A→B" } else { "B→A" }, 2048.),
                ]
            };
            for (label, den) in groups {
                for (j, key) in [
                    "gain",
                    "net",
                    "memory",
                    "rate",
                    "center",
                    "rotation",
                    "rot_center",
                    "exact",
                    "nocap",
                ]
                .iter()
                .enumerate()
                .take(if stage == 15 { 3 } else { 9 })
                {
                    add(m, &format!("{label} {key}"), x.p, x.values[j] / den);
                }
            }
        }
    }
    if stage == 15 {
        m.insert(
            "Direction gap".into(),
            std::array::from_fn(|i| m["A→B"][i] - m["B→A"][i]),
        );
    } else {
        let mut f = output(&out.join("breakdown.csv"))?;
        writeln!(f, "class,price,waived_R,waived_S,response,prefixes")?;
        for (key, v) in breakdown {
            writeln!(f, "{key},{v}")?;
        }
        f.flush()?;
    }
    export.finish(out)?;
    Ok(())
}
#[test]
fn identical_settlements_still_count_distinct_subsets() {
    assert_eq!(distribution(1, 0, 3, 0), [0.75, 0., 0.25]);
    assert_eq!(distribution(0, 0, 6, 0), [0., 1., 0.]);
}
