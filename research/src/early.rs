//! Paired whole-root analyses. All metrics in a row share each draw.
use super::*;
use stats::{Pcg, bounds};
const N: usize = 32768;
type Cells = [Vec<Vec<f64>>; 4];
fn summarize(stage: usize, cells: Cells, labels: &[String], dest: Option<&Path>) -> Result {
    let mut rng = Pcg::new((stage * 10000 + 2001 + stage) as u32);
    let mut draws = vec![vec![[0.; 2]; 10001]; labels.len()];
    for (cell, data) in cells.iter().enumerate() {
        assert_eq!(data.len(), 8192);
        let dir = cell / 2;
        let mut weights = vec![0u16; 8192];
        for d in 0..=10000 {
            if d == 0 {
                weights.fill(1)
            } else {
                weights.fill(0);
                for _ in 0..8192 {
                    weights[rng.index(13)] += 1;
                }
            }
            let mut sums = vec![0.; labels.len()];
            for (&w, v) in weights.iter().zip(data) {
                if w != 0 {
                    for (x, &y) in sums.iter_mut().zip(v) {
                        *x += w as f64 * y;
                    }
                }
            }
            for (series, sum) in draws.iter_mut().zip(sums) {
                series[d][dir] += sum / 16384.;
            }
        }
    }
    let mut report = format!(
        "# Stage {stage} · Paired whole-root analysis\n\n32,768 roots and 10,000 stratified draws. Pointwise 95% intervals.\n\n| Measure | Pooled | A→B | B→A | Difference |\n| --- | --- | --- | --- | --- |\n"
    );
    for (label, d) in labels.iter().zip(draws) {
        report.push_str(&format!("| {label} |"));
        for [a, b] in [[0.5, 0.5], [1., 0.], [0., 1.], [1., -1.]] {
            let f = |r: &[f64; 2]| a * r[0] + b * r[1];
            let [l, h] = bounds(d[1..].iter().map(f).collect());
            report.push_str(&format!(" {:.2} [{l:.2}, {h:.2}] |", f(&d[0])));
        }
        report.push('\n');
    }
    if let Some(p) = dest {
        fs::write(p.join("README.md"), &report)?;
    }
    print!("{report}");
    Ok(())
}
fn names(s: &str) -> Vec<String> {
    s.split('|').map(str::to_owned).collect()
}
fn branch(s: &str) -> usize {
    match s {
        "acquisition" => 0,
        "true-reversal" => 1,
        "sham" => 2,
        _ => panic!("unknown phase"),
    }
}
fn discovery(data: &Path, cells: &mut Cells) -> Result<Vec<String>> {
    let mut visits = vec![[false; 3]; N];
    let mut score = vec![[[-1; 3]; 3]; N];
    let mut strata = vec![None; N];
    rows(data.join("diagnostics.csv.gz"), |_, r| {
        let i = n(r[0]) - 20000;
        let b = branch(r[4]);
        if n(r[5]) == 4096 {
            visits[i][b] = !r[6].is_empty() && n(r[6]) > 0;
        }
    })?;
    rows(data.join("assays.csv.gz"), |_, r| {
        let i = n(r[0]) - 20000;
        let b = branch(r[4]);
        let k = 2 * n(r[1]) + n(r[3]);
        assert_eq!(*strata[i].get_or_insert(k), k);
        assert_eq!(n(r[2]), n(r[1]) ^ 1);
        let a = match r[6] {
            "active" => 0,
            "replay" => 1,
            "action-blind" => 2,
            "frozen-new" => return,
            _ => panic!(),
        };
        let z = int(r[7]);
        assert_eq!(z, int(r[8]) + int(r[9]));
        assert_eq!(z, (10..14).map(|j| int(r[j])).sum());
        if b == 0 || r[5] == "4096" {
            assert_eq!(score[i][b][a], -1);
            score[i][b][a] = z;
        }
    })?;
    for (i, [pre, t, s]) in score.into_iter().enumerate() {
        assert!([pre, t, s].iter().flatten().all(|v| (0..=32).contains(v)));
        let [a, r, b] = [0, 1, 2].map(|j| (t[j] - s[j]) as f64 * 3.125);
        let switch = |k: usize, v: i32| {
            if pre[0] < 16 && v > 16 && visits[i][k] {
                100.
            } else {
                0.
            }
        };
        cells[strata[i].unwrap()].push(vec![
            a - r,
            a,
            r,
            b,
            switch(1, t[0]) - switch(2, s[0]),
            100. - 3.125 * pre[0] as f64,
            3.125 * t[0] as f64,
            100. - 3.125 * s[0] as f64,
        ]);
    }
    Ok(names(
        "Active minus exact replay|Active reversal effect|Exact replay reversal effect|Action-blind reversal effect|Within-learner switch excess|Pre-switch old marker|Final new marker in true reversal|Final old marker in sham",
    ))
}
fn revisit(data: &Path, cells: &mut Cells, dest: Option<&Path>) -> Result<Vec<String>> {
    let mut offsets = [[0usize; 6]; 64];
    let mut stratum = 0;
    let mut before = [0; 3];
    let mut vals = [[[0.; 3]; 2]; 3];
    let mut ends = [[0.; 2]; 3];
    let mut shares = [[[0.; 3]; 2]; 3];
    let mut restored = [0.; 3];
    let mut cmds = [0; 64];
    let mut times = [0; 64];
    let mut labels = Vec::new();
    let policies = ["baseline", "surprise", "random"];
    let count = rows(data.join("blocks.csv.gz"), |i, r| {
        assert_eq!(n(r[0]), 60000 + i / 6);
        let p = i % 6 / 2;
        let b = i % 2;
        assert_eq!(r[3], policies[p]);
        assert_eq!(branch(r[4]), b + 1);
        if i % 6 == 0 {
            stratum = 2 * n(r[1]) + n(r[2]);
            before = [14, 19, 24].map(|j| int(r[j]));
        }
        assert_eq!(stratum, 2 * n(r[1]) + n(r[2]));
        assert_eq!(before, [14, 19, 24].map(|j| int(r[j])));
        for row in r[14..134].chunks_exact(5) {
            assert_eq!(
                int(row[4]),
                12 * (int(row[1]) + int(row[2]) + int(row[3]) - 32) - 64
            );
        }
        for (j, pre) in before.iter().enumerate() {
            shares[p][b][j] = n(r[119 + 5 * j]) as f64 * 3.125;
            vals[p][b][j] = if *pre < 16 && n(r[5]) > 0 && n(r[119 + 5 * j]) > 16 {
                100.
            } else {
                0.
            };
        }
        ends[p][b] = n(r[119]) as f64 * 3.125;
        if b == 0 {
            restored[p] = n(r[9]) as f64 * 3.125;
        }
        let mut triggers = [0; 3];
        let mut ne = 0;
        for (j, event) in r[134].split('|').filter(|s| !s.is_empty()).enumerate() {
            let z: Vec<_> = event.split(':').collect();
            let t = n(z[0]);
            assert_eq!((t - 1) / 64, j);
            let k = match z[1] {
                "Alarm" => 0,
                "Deadline" => {
                    assert_eq!(t % 64, 0);
                    1
                }
                "Random" => 2,
                _ => panic!(),
            };
            assert_eq!(k == 2, p == 2);
            if p == 1 && b == 0 {
                cmds[j] = n(z[3]);
            }
            assert_eq!(cmds[j], n(z[3]));
            if p == 2 {
                if b == 0 {
                    times[j] = t
                }
                assert_eq!(times[j], t);
            }
            offsets[(t - 1) % 64][2 * k + b] += 1;
            triggers[k] += 1;
            ne += 1;
        }
        assert_eq!(ne, if p == 0 { 0 } else { 64 });
        assert_eq!(triggers, [10, 11, 12].map(|j| n(r[j])));
        if i % 6 == 5 {
            let mut v = Vec::new();
            let mut add = |s: String, x: f64| {
                if i == 5 {
                    labels.push(s);
                }
                v.push(x);
            };
            let d = |a: usize, j: usize| vals[a][0][j] - vals[a][1][j];
            for (a, b) in [(1, 0), (1, 2), (2, 0)] {
                let k = format!("{} minus {}", policies[a], policies[b]);
                add(format!("{k} D"), d(a, 0) - d(b, 0));
                add(format!("{k} switch gain"), vals[a][0][0] - vals[b][0][0]);
                let trapped = |i: usize| {
                    if before[0] < 16 && ends[i][0] < 50. {
                        100.
                    } else {
                        0.
                    }
                };
                add(
                    format!("{k} persistence reduction"),
                    trapped(b) - trapped(a),
                );
            }
            add("Initial old %".into(), 100. - 3.125 * before[0] as f64);
            for (a, policy) in policies.iter().enumerate() {
                for (key, x) in [
                    ("D", d(a, 0)),
                    ("new %", ends[a][0]),
                    ("sham old %", 100. - ends[a][1]),
                    ("restoration loss", ends[a][0] - restored[a]),
                    ("replay D", d(a, 1)),
                    ("replay share effect", shares[a][0][1] - shares[a][1][1]),
                    ("blind D", d(a, 2)),
                    ("blind share effect", shares[a][0][2] - shares[a][1][2]),
                    ("replay active advantage", d(a, 0) - d(a, 1)),
                    ("blind active advantage", d(a, 0) - d(a, 2)),
                ] {
                    add(format!("{policy} {key}"), x);
                }
            }
            cells[stratum].push(v);
        }
    })?;
    assert_eq!(count, N * 6);
    if let Some(dir) = dest {
        let mut f = output(&dir.join("trigger-times.csv"))?;
        writeln!(
            f,
            "offset,alarm_reversal,alarm_sham,deadline_reversal,deadline_sham,random_reversal,random_sham"
        )?;
        for (i, a) in offsets.iter().enumerate() {
            write!(f, "{}", i + 1)?;
            for v in a {
                write!(f, ",{v}")?;
            }
            writeln!(f)?;
        }
        f.flush()?;
    }
    Ok(labels)
}
#[derive(Default, Clone, Copy)]
struct Readout {
    freq: [usize; 2],
    cmd: [f64; 2],
    acc: [f64; 7],
    pairs: [f64; 3],
    choice: f64,
}
fn command(stage: usize, data: &Path, cells: &mut Cells) -> Result<Vec<String>> {
    let mut labels = Vec::new();
    let mut strata = vec![0; N];
    let mut results = vec![[[Readout::default(); 4]; 3]; N];
    let mut initial = vec![[[Readout::default(); 2]; 3]; N];
    let mut acquisition = None;
    let base = if stage == 12 { 100000 } else { 140000 };
    for (policy, prefix) in ["R-", "S-", "C-"].into_iter().enumerate() {
        if stage == 12 && policy > 0 {
            break;
        }
        let name = if stage == 12 {
            "scores.csv.gz".into()
        } else {
            format!("{prefix}scores.csv.gz")
        };
        let mut total = 0;
        let mut hash = Sha256::new();
        let mut free = [0; 25];
        let count = rows(data.join(name), |i, r| {
            let root = i / 30;
            let site = i % 2;
            let k = i % 30 / 2;
            let old = n(r[1]);
            assert_eq!(n(r[0]), base + root);
            let cell = 2 * old + n(r[2]);
            if policy == 0 && i % 30 == 0 {
                strata[root] = cell;
            }
            assert_eq!(strata[root], cell);
            assert_eq!(n(r[5]), old ^ site);
            let branch = k.div_ceil(7);
            assert_eq!(branch, n(r[3]));
            let t = if k == 0 { 0 } else { 64 << ((k - 1) % 7) };
            assert_eq!(n(r[4]), t);
            assert_eq!(r[7..20], r[59..72]);
            assert_eq!(r[72..86], r[121..135]);
            if k == 0 {
                hash.update(r.join(",").as_bytes());
            }
            for a in 0..5 {
                for j in 0..5 {
                    let x = int(r[15 + 13 * a + j]);
                    if site == 0 {
                        free[5 * a + j] = x
                    } else {
                        assert_eq!(x, free[5 * a + j]);
                    }
                }
                for j in 0..4 {
                    let z = 7 + 13 * a + j;
                    assert_eq!(n(r[z]) + n(r[z + 4]), n(r[7 + j]) + n(r[11 + j]));
                }
            }
            for (j, value) in r.iter().enumerate().take(135).skip(72) {
                assert!(n(value) <= if (j - 72) % 7 < 4 { 16 } else { 32 });
            }
            let freq = [0, 1].map(|j| (7 + j * 4..11 + j * 4).map(|x| n(r[x])).sum::<usize>());
            for (j, &count) in freq.iter().enumerate() {
                assert_eq!(count, (20 + j * 4..24 + j * 4).map(|x| n(r[x])).sum());
            }
            total += freq[0] + freq[1];
            if site == 1 {
                assert_eq!(total, 512 + t);
                total = 0;
            }
            let correct = |j: usize| {
                (72 + 7 * j..76 + 7 * j).map(|x| n(r[x])).sum::<usize>() as f64 * 100. / 64.
            };
            if site == usize::from(branch == 1) {
                assert_eq!(correct(6), 50.);
                for j in [0, 2, 4] {
                    assert_eq!(correct(j) + correct(j + 1), 100.);
                }
            }
            if k == 0 {
                if policy == 0 {
                    initial[root][policy][site] = Readout {
                        freq,
                        choice: n(r[15]) as f64 * 3.125,
                        ..Default::default()
                    };
                } else {
                    initial[root][policy][site] = initial[root][0][site];
                }
            }
            if t != 4096 {
                return;
            }
            let cmd = [0, 1].map(|j| (n(r[72 + j]) + n(r[74 + j])) as f64 * 3.125);
            let pairs = [76, 77, 78].map(|j| n(r[j]) as f64 * 3.125);
            results[root][policy][(branch - 1) * 2 + site] = Readout {
                freq,
                cmd,
                acc: std::array::from_fn(correct),
                pairs,
                choice: n(r[15]) as f64 * 3.125,
            };
        })?;
        assert_eq!(count, N * 30);
        let hash = hash.finalize();
        assert_eq!(*acquisition.get_or_insert(hash), hash);
    }
    if stage == 13 {
        let mut seen = vec![false; N * 6];
        let mut times = [0; 64];
        let mut fair = [0; 64];
        let mut sites = [0; 64];
        rows(data.join("slots.csv.gz"), |i, r| {
            let p = match r[0] {
                "R" => 0,
                "S" => 1,
                "C" => 2,
                _ => panic!(),
            };
            let index = (n(r[1]) - base) * 6 + p * 2 + n(r[2]) - 1;
            assert!(!std::mem::replace(&mut seen[index], true));
            assert_eq!(index, i);
            let mut ties = 0;
            assert_eq!((3..7).map(|j| n(r[j])).sum::<usize>(), 64);
            if p > 0 {
                assert_eq!([n(r[7]), n(r[8])], [32, 32]);
            }
            let mut marker = [0; 2];
            let mut changed = [0; 4];
            for (j, s) in r[14].split_whitespace().enumerate() {
                let v: Vec<_> = s.split('.').collect();
                assert_eq!((n(v[0]) - 1) / 64, j);
                let (m, c) = (n(v[2]) / 10, n(v[2]) % 10);
                marker[m] += 1;
                changed[usize::from(n(v[1]) / 10 != m) + 2 * usize::from(n(v[1]) % 10 != c)] += 1;
                if i % 6 == 0 {
                    times[j] = n(v[0]);
                    fair[j] = c;
                }
                assert_eq!(times[j], n(v[0]));
                if p == 0 {
                    assert_ne!(n(v[1]) / 10, m);
                } else {
                    if i % 6 == 2 {
                        sites[j] = m;
                        if j % 2 == 1 {
                            assert_ne!(sites[j - 1], m);
                        }
                    }
                    assert_eq!(sites[j], m);
                }
                if n(v[3]) == n(v[4]) {
                    ties += 1;
                }
                if p != 2 || n(v[3]) == n(v[4]) {
                    assert_eq!(c, fair[j]);
                }
                if p == 2 {
                    assert!(n(v[3 + c]) <= n(v[4 - c]));
                }
            }
            assert_eq!(changed, [3, 4, 5, 6].map(|j| n(r[j])));
            assert_eq!(marker, [n(r[7]), n(r[8])]);
            assert_eq!(n(r[9]), ties);
            assert_eq!(
                int(r[13]),
                12 * (int(r[10]) + int(r[11]) + int(r[12]) - 4096) - 8192
            );
        })?;
        assert!(seen.iter().all(|x| *x));
    }
    for (i, policies) in results.iter().enumerate() {
        let mut v = Vec::new();
        let mut add = |s: String, x: f64| {
            if i == 0 {
                labels.push(s);
            }
            v.push(x);
        };
        let minority = |r: Readout| usize::from(r.freq[0] >= r.freq[1]);
        if stage == 12 {
            let r = policies[0][1];
            let [a, b, s, t, y, _, z] = r.acc;
            let m = minority(r);
            for (label, x) in [
                ("Historical pairing", a - s),
                ("Correct lookup", a - b),
                ("Shuffled lookup gap", s - t),
                ("Interaction", a - b - s + t),
                ("Active aligned", a),
                ("Active inverted", b),
                ("Shuffled aligned", s),
                ("Shuffled inverted", t),
                ("Command 0", r.cmd[0]),
                ("Command 1", r.cmd[1]),
                ("More sampled", r.cmd[1 - m]),
                ("Less sampled", r.cmd[m]),
                ("Same pulse, decisions differ", r.pairs[0]),
                ("Same pulse, both correct", r.pairs[1]),
                ("Fixed command, both correct", r.pairs[2]),
                ("Replay aligned", y),
                ("Blind", z),
                ("Active minus replay", a - y),
                ("Active minus blind", a - z),
            ] {
                add(label.to_owned(), x);
            }
            for (label, j) in [("Reversal old", 0), ("Sham old", 2), ("Sham new", 3)] {
                let a = policies[0][j].acc;
                add(format!("{label} history"), a[0] - a[2]);
                add(format!("{label} lookup"), a[0] - a[1]);
            }
        } else {
            let mut retained = [0.; 3];
            for (branch, j) in [("true", 1), ("sham", 2)] {
                let m = minority(policies[0][j]);
                let z = std::array::from_fn::<_, 3, _>(|a| {
                    let p = policies[a];
                    let r = p[j];
                    let own = minority(r);
                    let old = initial[i][a][j % 2];
                    let other = p[j ^ 1];
                    let new = p[j | 1];
                    let visited = new.freq.iter().sum::<usize>()
                        > initial[i][a][1].freq.iter().sum::<usize>();
                    let switched = 100.
                        * f64::from(initial[i][a][0].choice < 50. && visited && new.choice > 50.);
                    retained[a] += if j == 1 { switched } else { -switched };
                    [
                        r.cmd[m],
                        r.cmd[1 - m],
                        r.cmd[own],
                        r.cmd[1 - own],
                        r.cmd[1 - own] - r.cmd[own],
                        100. * f64::from(m != own),
                        r.cmd[minority(old)],
                        r.cmd[0],
                        r.cmd[1],
                        r.acc[0],
                        r.acc[2],
                        r.acc[0] - r.acc[2],
                        other.acc[0] - other.acc[2],
                        *r.freq.iter().min().unwrap() as f64,
                        if j == 1 { r.choice } else { 100. - r.choice },
                        switched,
                    ]
                });
                for (k, key) in [
                    "minority",
                    "majority",
                    "own",
                    "own_majority",
                    "gap",
                    "changed_rank",
                    "initial_rank",
                    "cmd0",
                    "cmd1",
                    "active",
                    "shuffled",
                    "H",
                    "shadow_H",
                    "coverage",
                    "choice",
                    "switch",
                ]
                .iter()
                .enumerate()
                {
                    let [r, s, c] = z.map(|x| x[k]);
                    for (label, x) in [
                        ("C-S", c - s),
                        ("C-R", c - r),
                        ("S-R", s - r),
                        ("R", r),
                        ("S", s),
                        ("C", c),
                    ] {
                        add(format!("{branch} {key} {label}"), x);
                    }
                }
            }
            let [r, s, c] = retained;
            for (label, x) in [
                ("C-S", c - s),
                ("C-R", c - r),
                ("S-R", s - r),
                ("R", r),
                ("S", s),
                ("C", c),
            ] {
                add(format!("retained {label}"), x);
            }
        }
        cells[strata[i]].push(v);
    }
    Ok(labels)
}
pub fn analyze(stage: usize, data: &Path, dest: Option<&Path>) -> Result {
    let mut cells = Cells::default();
    let labels = match stage {
        10 => discovery(data, &mut cells)?,
        11 => revisit(data, &mut cells, dest)?,
        _ => command(stage, data, &mut cells)?,
    };
    summarize(stage, cells, &labels, dest)
}
