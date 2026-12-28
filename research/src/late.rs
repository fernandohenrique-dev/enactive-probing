//! Assigned-life accounting and independent recovery of the registered outcomes.
use super::*;
use std::collections::{BTreeMap, HashMap};
const N: usize = 32768;
const H: usize = 4096;
pub fn base(stage: usize) -> usize {
    240000 + (stage - 14) * 100000
}
pub fn arms(stage: usize) -> Vec<&'static str> {
    match stage {
        14 => "L Y G E P R S L64 E64 P64",
        15 => "T Y G B L R S N T64 B64 L64 N64",
        16 => "A P C T N Api A0 G R S A64 P64 C64 T64 N64",
        17 => "H A D H1 K Y G R",
        _ => unreachable!(),
    }
    .split_whitespace()
    .collect()
}
pub fn files(dir: &Path, stage: usize, name: &str) -> Vec<PathBuf> {
    let width = match (stage, name) {
        (17, _) | (15 | 16, "trace") => 8,
        (_, "lives" | "scores" | "slots") => 32,
        (14, _) | (_, "training" | "tables") => 128,
        _ => 32,
    };
    if width == 128 {
        return vec![dir.join(format!("{name}.csv.gz"))];
    }
    (0..128)
        .step_by(width)
        .map(|i| dir.join(format!("{name}-{i:03}.csv.gz")))
        .collect()
}
#[derive(Default, Clone, Copy)]
pub struct Life {
    t: u16,
    death: u8,
    b: u16,
    first: u16,
    slots: u8,
    last: u16,
    retained: bool,
    energy: u16,
    pay: i32,
    area: usize,
    final_new: i32,
}
#[derive(Default)]
struct Total {
    bouts: usize,
    redirect: usize,
    success: usize,
    ends: [usize; 3],
}
pub type Panels = BTreeMap<String, [f64; 128]>;
fn gain(data: &Path, stage: usize, metrics: &mut Panels) -> Result {
    let mut groups = HashMap::<[usize; 6], [f64; 4]>::new();
    let mut seen = vec![false; N * 8 * if stage == 14 { 1 } else { 2 }];
    let mut memory = [0.; 128];
    let mut decisions = vec![0; N * 8];
    for path in files(data, stage, "forks") {
        rows(path, |_, r| {
            let i = n(r[0]) - base(stage);
            let k = n(r[1]);
            let p = i / 256;
            let (j, key) = if stage == 14 {
                assert!(!std::mem::replace(&mut seen[i * 8 + k], true));
                decisions[i * 8 + k] = int(r[2]);
                (2, [p, k, 0, 0, 0, 0])
            } else {
                let offset = match r[2] {
                    "12" => 0,
                    "48" => 1,
                    _ => panic!(),
                };
                assert!(!std::mem::replace(
                    &mut seen[(i * 8 + k) * 2 + offset],
                    true
                ));
                if r[3] != "0" {
                    return;
                }
                (
                    10,
                    [
                        p,
                        k,
                        offset,
                        n(r[4]),
                        usize::from(n(r[6]) >= 8),
                        n(r[9]) % 3,
                    ],
                )
            };
            let d = int(r[j]) as f64;
            assert!(d == 0. || d == 1.);
            let effect = (int(r[j + 2]) - int(r[j + 1])) as f64 * 100. / 256.;
            let g = groups.entry(key).or_default();
            g[0] += 1.;
            g[1] += d;
            g[2] += effect;
            g[3] += d * effect;
            memory[p] += d * (int(r[j + 2]) - int(r[j + 3])) as f64 * 100. / 256.;
        })?;
    }
    assert!(seen.iter().all(|x| *x));
    let mut primary = [0.; 128];
    let den = if stage == 14 { 2048. } else { 4096. };
    let mut groups: Vec<_> = groups.into_iter().collect();
    groups.sort_unstable_by_key(|x| x.0);
    for (key, [count, d, delta, net]) in groups {
        primary[key[0]] += (net - d * delta / count) / den;
    }
    metrics.insert(
        if stage == 14 {
            "Timing gain"
        } else {
            "Primary"
        }
        .into(),
        primary,
    );
    metrics.insert("Retained evidence".into(), memory.map(|x| x / den));
    if stage == 14 {
        for (label, flag) in [("Reserve flip", 2), ("Price flip", 1)] {
            let mut v = [0.; 128];
            for (i, a) in decisions.chunks_exact(8).enumerate() {
                for k in 0..8 {
                    if a[k] != a[k ^ flag] {
                        v[i / 256] += 100. / 2048.;
                    }
                }
            }
            metrics.insert(label.into(), v);
            for (dir, key) in [(1, "follow to redirect"), (-1, "redirect to follow")] {
                let mut result = [0.; 128];
                for (i, a) in decisions.chunks_exact(8).enumerate() {
                    for k in 0..8 {
                        if k & flag == 0 && a[k ^ flag] - a[k] == dir {
                            result[i / 256] += 100. / 1024.;
                        }
                    }
                }
                metrics.insert(
                    format!("{} {key}", label.split_once(" ").unwrap().0),
                    result,
                );
            }
        }
    }
    Ok(())
}
pub fn score(pre: i32, r: i32, s: i32, vr: bool, vs: bool) -> i32 {
    if !(0..16).contains(&pre) || r < 0 || s < 0 {
        return 0;
    }
    i32::from(vr && r > 16 && s < 16) - i32::from(vs && s > 16 && r < 16)
}
fn recognition(data: &Path, lives: &[Life], arms: &[&str], metrics: &mut Panels) -> Result {
    let mut windows = vec![[-2; 3]; N * 4 * arms.len()];
    for path in files(data, 17, "windows") {
        rows(path, |_, z| {
            if !matches!(z[3], "0" | "48") {
                return;
            }
            let r = n(z[0]) - base(17);
            let k = n(z[1]);
            let a = arms.iter().position(|x| *x == z[2]).unwrap();
            let life = lives[(8 * r + k) * arms.len() + a];
            let j = if z[3] == "0" { 0 } else { 1 + k / 4 };
            let x = int(z[4]);
            assert_eq!(x >= 0, life.t as usize >= life.b as usize + n(z[3]));
            let entry = &mut windows[(r * 4 + k % 4) * arms.len() + a][j];
            assert_eq!(*entry, -2);
            *entry = x;
        })?;
    }
    for (a, arm) in arms.iter().enumerate() {
        let mut v = [0.; 128];
        let mut positive = [0.; 128];
        let mut negative = [0.; 128];
        for r in 0..N {
            for k in 0..4 {
                let i = (8 * r + k) * arms.len() + a;
                let [pre, t, s] = windows[(4 * r + k) * arms.len() + a];
                assert!(pre >= -1 && t >= -1 && s >= -1);
                let visit = |l: Life| l.first >= l.b && l.first < l.b + 48;
                let z = score(pre, t, s, visit(lives[i]), visit(lives[i + 4 * arms.len()]));
                v[r / 256] += z as f64 * 100. / 1024.;
                positive[r / 256] += z.max(0) as f64 * 100. / 1024.;
                negative[r / 256] += (-z).max(0) as f64 * 100. / 1024.;
            }
        }
        for (name, x) in [
            ("recognition48", v),
            ("positive48", positive),
            ("negative48", negative),
        ] {
            metrics.insert(format!("{name} {arm}"), x);
        }
        if a > 0 {
            metrics.insert(
                format!("recognition48 H-{arm}"),
                std::array::from_fn(|p| metrics["recognition48 H"][p] - v[p]),
            );
        }
    }
    Ok(())
}
fn curves(
    out: &Path,
    arms: &[&str],
    stage: usize,
    totals: &[Total],
    mut alive: Vec<Vec<usize>>,
) -> Result {
    for (j, v) in alive.iter_mut().enumerate() {
        v[0] = N;
        for t in 1..=H {
            v[t] = v[t - 1] - v[t];
        }
        assert_eq!(v[..H].iter().sum::<usize>(), totals[j].bouts);
        assert_eq!(v[H], totals[j].ends[0]);
    }
    let mut f = output(&out.join("survival.csv"))?;
    if stage == 17 {
        writeln!(f, "arm,context,t,alive")?;
        for (j, y) in alive.iter().enumerate() {
            for (t, n) in y.iter().enumerate() {
                writeln!(f, "{},{},{t},{n}", arms[j / 8], j % 8)?;
            }
        }
    } else {
        let mut order: Vec<_> = (0..alive.len()).collect();
        order.sort_by_key(|&j| arms[j / 8]);
        write!(f, "bouts")?;
        for &j in &order {
            write!(f, ",{}_{}", arms[j / 8], j % 8)?;
        }
        writeln!(f)?;
        for (t, _) in alive[0].iter().enumerate().skip(1) {
            write!(f, "{t}")?;
            for &j in &order {
                write!(f, ",{}", alive[j][t])?;
            }
            writeln!(f)?;
        }
    }
    f.flush()?;
    let mut f = output(&out.join("dashboard.csv"))?;
    for a in 0..arms.len() {
        for k in 0..=8 {
            let range = if k == 8 {
                8 * a..8 * a + 8
            } else {
                8 * a + k..8 * a + k + 1
            };
            let mean = |get: &dyn Fn(usize) -> usize| {
                range.clone().map(get).sum::<usize>() as f64 / (range.len() * N) as f64
            };
            let values = [
                a as f64,
                k as f64,
                mean(&|j| totals[j].bouts) * 100. / 4096.,
                mean(&|j| totals[j].redirect),
                mean(&|j| totals[j].success) * 100.,
            ];
            for x in values {
                write!(f, "{x:.8},")?;
            }
            for t in (0..=H).step_by(64) {
                if t > 0 {
                    write!(f, ",")?;
                }
                write!(f, "{:.8}", mean(&|j| alive[j][t]) * 100.)?;
            }
            writeln!(f)?;
        }
    }
    f.flush()?;
    Ok(())
}
pub fn analyze(stage: usize, data: &Path, dest: Option<&Path>, archive: &Path) -> Result {
    let arms = arms(stage);
    let m = arms.len();
    let mut lives = vec![Life::default(); N * 8 * m];
    let mut totals: Vec<Total> = (0..8 * m).map(|_| Total::default()).collect();
    let mut deaths = vec![vec![0; H + 1]; 8 * m];
    let mut assignment = vec![None; N];
    let mut duration = vec![[0.; 128]; m];
    let mut branch = vec![[[0.; 128]; 2]; m];
    let mut metrics = Panels::new();
    let index = |root: usize, k: usize, a: usize| (root * 8 + k) * m + a;
    for file in files(data, stage, "lives") {
        rows(file, |_, r| {
            let i = n(r[0]) - base(stage);
            let k = n(r[4]);
            let a = arms.iter().position(|x| *x == r[5]).unwrap();
            let [old, pol, b] = [1, 2, 3].map(|j| n(r[j]));
            assert!(old < 2 && pol < 2 && (1..=256).contains(&b) && k < 8);
            assert_eq!(*assignment[i].get_or_insert((old, pol, b)), (old, pol, b));
            let [t, d, e, area, red1, red2, first] = [7, 8, 9, 10, 16, 18, 19].map(|j| n(r[j]));
            let slots = (15..19).map(|j| n(r[j])).sum::<usize>();
            let redirect = red1 + red2;
            assert!(slots <= 64 && (r[5] == "S" || redirect == slots));
            if r[5] == "G" {
                assert_eq!(slots, 0);
            }
            assert!((1..=H).contains(&t) && area <= 256 * t && e <= 256 && d <= 2);
            assert_eq!(e > 0, d == 0);
            assert_eq!(int(r[26]) >= 0, d == 0);
            assert!(d != 0 || t == H);
            assert!(first == 0 || (first >= b && first <= t - usize::from(d == 1)));
            let quote = 2 * t + 4 * (k % 2) * redirect;
            assert!(n(r[12]) <= quote && (n(r[12]) == quote || d == 1));
            assert_eq!(int(r[11]) % 12, 0);
            assert_eq!(
                e as i32,
                64 + 128 * ((k / 2) % 2) as i32 - int(r[12]) + int(r[11]) - int(r[13]) + int(r[14])
            );
            let item = &mut lives[index(i, k, a)];
            assert_eq!(item.t, 0);
            *item = Life {
                t: t as u16,
                death: d as u8,
                b: b as u16,
                first: first as u16,
                slots: slots as u8,
                last: 0,
                retained: n(r[25]) < 16 && first > 0 && int(r[26]) > 16,
                energy: e as u16,
                pay: int(r[11]),
                area,
                final_new: int(r[26]),
            };
            let j = a * 8 + k;
            let stat = &mut totals[j];
            stat.ends[d] += 1;
            stat.bouts += t;
            stat.redirect += redirect;
            stat.success += usize::from(if stage == 17 {
                redirect == 0
            } else {
                n(r[25]) < 16 && first > 0 && int(r[26]) > 16
            });
            if d != 0 {
                deaths[j][t] += 1;
            }
            let contribution = t as f64 * 100. / 4096. / 2048.;
            duration[a][i / 256] += contribution;
            branch[a][k / 4][i / 256] += 2. * contribution;
        })?;
    }
    assert!(lives.iter().all(|x| x.t > 0));
    crate::training::audit(stage, data, &assignment)?;
    for panel in assignment.chunks_exact(256) {
        let mut counts = [0; 4];
        for &(old, pol, _) in panel.iter().flatten() {
            counts[old * 2 + pol] += 1;
        }
        assert_eq!(counts, [64; 4]);
    }
    let g = arms.iter().position(|s| *s == "G").unwrap();
    for root in 0..N {
        for k in 0..4 {
            for a in 0..m {
                let (x, y) = (lives[index(root, k, a)], lives[index(root, k + 4, a)]);
                if arms[a] != "Y" || stage >= 16 {
                    assert_eq!(x.t.min(x.b), y.t.min(y.b), "prefix {} {}", root, arms[a]);
                }
            }
            {
                let j = k * 2;
                let x = lives[index(root, j, g)];
                let y = lives[index(root, j + 1, g)];
                assert_eq!(
                    (x.t, x.energy, x.pay, x.death, x.area, x.final_new),
                    (y.t, y.energy, y.pay, y.death, y.area, y.final_new)
                );
            }
        }
    }
    let mut seen = vec![false; lives.len()];
    for path in files(data, stage, "slots") {
        rows(path, |_, z| {
            let i = index(
                n(z[0]) - base(stage),
                n(z[1]),
                arms.iter().position(|x| *x == z[2]).unwrap(),
            );
            assert!(!std::mem::replace(&mut seen[i], true));
            let mut t = 0;
            let mut count = 0;
            for s in z[3].split_terminator('.') {
                let delta = usize::from_str_radix(s, 16).unwrap();
                assert!(delta > 0);
                t += delta;
                count += 1;
            }
            lives[i].last = t as u16;
            assert_eq!(count, lives[i].slots);
            assert!(t <= lives[i].t as usize);
        })?;
    }
    assert!(seen.iter().all(|x| *x));
    for (a, arm) in arms.iter().enumerate() {
        metrics.insert(format!("Lifetime {arm}"), duration[a]);
        if a > 0 {
            let label = if stage == 17 {
                format!("v H-{arm}")
            } else {
                format!("{} minus {arm}", arms[0])
            };
            metrics.insert(
                label,
                std::array::from_fn(|p| duration[0][p] - duration[a][p]),
            );
            for (b, key) in ["Reversal", "Sham"].iter().enumerate() {
                metrics.insert(
                    format!("{key} {} minus {arm}", arms[0]),
                    std::array::from_fn(|p| branch[0][b][p] - branch[a][b][p]),
                );
            }
        }
    }
    match stage {
        14 | 15 => gain(data, stage, &mut metrics)?,
        17 => recognition(data, &lives, &arms, &mut metrics)?,
        _ => {}
    }
    if stage < 17 {
        if stage == 14 {
            for arm in ["G", "R", "S"] {
                for (label, branch) in [("True", "Reversal"), ("Sham", "Sham")] {
                    metrics.insert(
                        format!("Exploratory {label} L minus {arm}"),
                        metrics[&format!("{branch} L minus {arm}")],
                    );
                }
            }
        }
        let random = arms.iter().position(|s| *s == "R").unwrap();
        let mut retained = [0.; 128];
        let mut end = [0.; 128];
        let mut direction = [[0.; 128]; 2];
        let mut availability = [[0.; 128]; 3];
        let mut prices = vec![[[0.; 128]; 2]; m];
        let mut by_context = [[0.; 128]; 8];
        for i in 0..N {
            let p = i / 256;
            let old = assignment[i].unwrap().0;
            for k in 0..8 {
                let get = |a| lives[index(i, k, a)];
                let x = get(0);
                let y = get(1);
                let diff = (x.t as f64 - y.t as f64) * 100. / 4096.;
                direction[old][p] += diff / 1024.;
                by_context[k][p] += diff / 256.;
                retained[p] += (f64::from(x.retained) - f64::from(get(random).retained))
                    * (if k < 4 { 100. } else { -100. })
                    / 1024.;
                if stage == 16 {
                    end[p] +=
                        (f64::from(x.death == 0) - f64::from(get(6).death == 0)) * 100. / 2048.;
                    for (j, offset) in [0, 12, 48].into_iter().enumerate() {
                        let ok = |l: Life| {
                            f64::from(
                                l.t >= l.b + offset && (l.slots < 64 || l.last >= l.b + offset),
                            )
                        };
                        availability[j][p] += (ok(x) - ok(y)) * 100. / 2048.;
                    }
                    for (a, z) in prices.iter_mut().enumerate().take(10).skip(1) {
                        z[k % 2][p] += (x.t as f64 - get(a).t as f64) * 100. / 4096. / 1024.;
                    }
                }
            }
        }
        metrics.insert(
            if stage == 14 {
                "Discovery L minus R".to_string()
            } else {
                format!("Retained {} minus R", arms[0])
            },
            retained,
        );
        if stage != 15 {
            metrics.insert(
                "Direction gap".into(),
                std::array::from_fn(|i| direction[0][i] - direction[1][i]),
            );
            for (j, label) in ["A→B", "B→A"].iter().enumerate() {
                metrics.insert(
                    if stage == 14 {
                        label.to_string()
                    } else {
                        format!("{label} A minus P")
                    },
                    direction[j],
                );
            }
        }
        if stage == 14 {
            for (k, z) in by_context.iter().enumerate() {
                metrics.insert(
                    format!(
                        "{}/{}/{}",
                        if k < 4 { "true" } else { "sham" },
                        64 + 128 * (k / 2 % 2),
                        4 * (k % 2)
                    ),
                    *z,
                );
            }
            for (label, mask, value) in [
                ("Reversal", 4, 0),
                ("Sham", 4, 4),
                ("Free redirect", 1, 0),
                ("Paid redirect", 1, 1),
                ("Low reserve", 2, 0),
                ("High reserve", 2, 2),
            ] {
                metrics.insert(
                    label.into(),
                    std::array::from_fn(|p| {
                        (0..8)
                            .filter(|k| k & mask == value)
                            .map(|k| by_context[k][p])
                            .sum::<f64>()
                            / 4.
                    }),
                );
            }
            metrics.insert(
                "Price × reserve".into(),
                std::array::from_fn(|p| {
                    [0, 4]
                        .map(|j| {
                            by_context[j + 1][p] - by_context[j][p] - by_context[j + 3][p]
                                + by_context[j + 2][p]
                        })
                        .iter()
                        .sum::<f64>()
                        / 2.
                }),
            );
        }
        if stage == 16 {
            metrics.insert("End survival A minus A0".into(), end);
            metrics.insert(
                "A minus P bouts".into(),
                metrics["A minus P"].map(|x| x * 40.96),
            );
            for (i, o) in [0, 12, 48].into_iter().enumerate() {
                metrics.insert(format!("Available b+{o} A minus P"), availability[i]);
            }
            for (i, x) in prices.iter().enumerate().take(10).skip(1) {
                for (j, label) in ["Free", "Paid"].iter().enumerate() {
                    metrics.insert(format!("{label} A minus {}", arms[i]), x[j]);
                }
            }
        }
        if let Some(dir) = dest.filter(|_| stage >= 15) {
            crate::decisions::rebuild(stage, data, &mut metrics, &assignment, dir)?;
            let reference = archive.join("panels.csv");
            let header = BufReader::new(File::open(&reference)?)
                .lines()
                .next()
                .unwrap()?;
            let keys: Vec<_> = header.split(',').skip(1).collect();
            let mut f = output(&dir.join("panels.csv"))?;
            writeln!(f, "{header}")?;
            for i in 0..128 {
                write!(f, "{i}")?;
                for key in &keys {
                    write!(
                        f,
                        ",{}",
                        metrics.get(*key).unwrap_or_else(|| panic!("Missing {key}"))[i]
                    )?;
                }
                writeln!(f)?;
            }
            f.flush()?;
            rows(reference, |i, r| {
                for (j, &key) in keys.iter().enumerate() {
                    let actual = metrics[key][i];
                    let published = r[j + 1].parse::<f64>().unwrap();
                    assert!(
                        (actual - published).abs() < 1e-8,
                        "{key} panel {i}: {actual} vs {published}"
                    );
                }
            })?;
            stats::recompute(stage, dir, archive)?;
        }
    }
    let primary = match stage {
        14 => "L minus Y",
        15 => "Primary",
        16 => "A minus P",
        17 => "recognition48 H-A",
        _ => unreachable!(),
    };
    let draws = stats::Draws::new(stage);
    let mut summary = format!(
        "# Stage {stage} · Assigned outcomes\n\n32,768 held-out roots across 128 paired panels. All deaths count.\n\n| Measure | Estimate | 95% lower | 95% upper |\n| --- | ---: | ---: | ---: |\n"
    );
    let mut csv = String::from("measure,estimate,low,high\n");
    let mut estimates = BTreeMap::new();
    for (key, x) in &metrics {
        let [a, b, c] = draws.ci(x);
        estimates.insert(key, [a, b, c]);
        csv.push_str(&format!("{key},{a},{b},{c}\n"));
        summary.push_str(&format!("| {key} | {a:.6} | {b:.6} | {c:.6} |\n"));
    }
    let result = draws.ci(&metrics[primary]);
    println!("Stage {stage} · {primary} {result:?}");
    if stage >= 15 {
        let mut count = 0;
        let mut found = false;
        rows(archive.join("intervals.csv"), |_, r| {
            if let Some(&x) = estimates.get(&r[0].to_owned()) {
                stats::compare(x, [1, 2, 3].map(|i| r[i].parse().unwrap()), r[0]);
                count += 1;
                found |= r[0] == primary;
            }
        })?;
        assert!(found);
        println!("Matched {count} published intervals from raw records.");
    } else {
        assert!(
            fs::read_to_string(archive.join("README.md"))?.contains(&format!(
                "| L minus Y | {:.3} | {:.3} | {:.3} |",
                result[0], result[1], result[2]
            ))
        );
    }
    if let Some(dir) = dest {
        curves(dir, &arms, stage, &totals, deaths)?;
        if stage == 17 {
            crate::maintenance::rebuild(data, dir, archive)?;
        }
        if stage >= 15 {
            summary = crate::report::render(dir, stage)?;
        } else {
            let original = fs::read_to_string(archive.join("README.md"))?;
            let mut matched = 0;
            for line in original
                .split("| Measure | Estimate | Lower | Upper |")
                .last()
                .unwrap()
                .lines()
                .skip(2)
                .take_while(|s| s.starts_with("| "))
            {
                let key = line.split("|").nth(1).unwrap().trim();
                let [x, l, h] = estimates[&key.to_string()];
                assert_eq!(line, format!("| {key} | {x:.3} | {l:.3} | {h:.3} |"));
                matched += 1;
            }
            assert_eq!(matched, 52);
            println!("Matched all {matched} published Stage 14 intervals at displayed precision.");
        }
        fs::write(dir.join("outcomes.csv"), csv)?;
        fs::write(dir.join("README.md"), summary)?;
        let mut f = output(&dir.join("contributions.csv"))?;
        writeln!(f, "measure,panel,value")?;
        for (key, v) in metrics {
            for (i, x) in v.iter().enumerate() {
                writeln!(f, "{key},{i},{x}")?;
            }
        }
        f.flush()?;
    }
    Ok(())
}
pub fn breakdown(dir: &Path, dest: &Path) -> Result {
    let mut lookup = HashMap::new();
    let parse = |file: &str, keys: &[&str]| -> io::Result<Vec<usize>> {
        let header = BufReader::new(input(&dir.join(file))?)
            .lines()
            .next()
            .unwrap()?;
        Ok(keys
            .iter()
            .map(|k| header.split(',').position(|x| x == *k).unwrap())
            .collect())
    };
    let d = parse("decisions.csv.gz", &["code", "n"])?;
    rows(dir.join("decisions.csv.gz"), |_, r| {
        if r[2] == "12" && n(r[1]) < 4 {
            assert!(
                lookup
                    .insert(
                        (n(r[0]), n(r[1])),
                        (
                            r[d[0]].parse::<f64>().unwrap_or(f64::NAN),
                            r[d[1]].parse::<f64>().unwrap_or(f64::NAN)
                        )
                    )
                    .is_none()
            );
        }
    })?;
    let c = parse(
        "effects.csv.gz",
        &["pattern", "price", "RW_end", "SW_end", "energy"],
    )?;
    let mut groups = BTreeMap::new();
    rows(dir.join("effects.csv.gz"), |_, r| {
        if r[2] != "0" {
            return;
        }
        let (code, count) = lookup.remove(&(n(r[0]), n(r[1]))).unwrap();
        let pattern = int(r[c[0]]);
        if !matches!(pattern, 10 | 12) {
            return;
        }
        let response = if count == 0. {
            "only ordinary"
        } else if count == 12. {
            "only redirected"
        } else if code == 1. {
            "tied"
        } else if code == 0. {
            "redirects lower"
        } else {
            assert_eq!(code, 2.);
            "ordinary lower"
        };
        let [wr, ws] = [2, 3].map(|j| usize::from(int(r[c[j]]) - int(r[c[4]]) <= -12));
        *groups
            .entry(format!("{pattern:04b},{},{wr},{ws},{response}", r[c[1]]))
            .or_insert(0) += 1;
    })?;
    assert!(lookup.is_empty());
    let mut out = output(dest)?;
    writeln!(out, "class,price,waived_R,waived_S,response,prefixes")?;
    for (k, x) in groups {
        writeln!(out, "{k},{x}")?;
    }
    out.flush()?;
    Ok(())
}
#[test]
fn recognition_requires_both_worlds_and_a_visit() {
    assert_eq!(score(15, 17, 15, true, false), 1);
    assert_eq!(score(0, 0, 32, false, true), -1);
    for p in [-1, 16, 32] {
        assert_eq!(score(p, 32, 0, true, true), 0);
    }
    assert_eq!(score(0, 32, 0, false, true), 0);
    assert_eq!(score(0, 32, -1, true, true), 0);
}
