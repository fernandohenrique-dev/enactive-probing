use super::*;
#[derive(Default, Clone)]
pub(super) struct Totals {
    counts: [[[[i64; 4]; 4]; 2]; 2],
}
impl Totals {
    pub fn add(&mut self, d: usize, x: usize, a: usize, p: usize, s: i32) {
        for (dst, v) in
            self.counts[d][x][a]
                .iter_mut()
                .zip([1, (p & 1) as i64, (p >> 1) as i64, i64::from(s)])
        {
            *dst += v;
        }
    }
    fn weighted(&mut self, other: &Totals, w: i64) {
        for d in 0..2 {
            for x in 0..2 {
                for a in 0..4 {
                    for j in 0..4 {
                        self.counts[d][x][a][j] += w * other.counts[d][x][a][j];
                    }
                }
            }
        }
    }
    fn measures(&self, d: usize, x: usize, a: usize) -> [f64; 6] {
        let mut sums = [0; 4];
        for dir in 0..2 {
            for family in 0..2 {
                if (d == 2 || dir == d) && (x == 2 || family == x) {
                    for (j, n) in sums.iter_mut().enumerate() {
                        *n += self.counts[dir][family][a][j]
                    }
                }
            }
        }
        let [n, rev, sham, z] = sums.map(|v| v as f64);
        let r = rev / n;
        let s = sham / n;
        let u = (r + s) / 2.;
        let disc = r - s;
        let q = rev / (rev + sham);
        if u > 0. {
            assert!((q - (0.5 + disc / (4. * u))).abs() < 1e-12);
        }
        [r, s, u, disc, q, z / n].map(|v| 100. * v)
    }
    fn effect(&self, d: usize, x: usize, l: usize, r: usize) -> [f64; 6] {
        let a = self.measures(d, x, l);
        let b = self.measures(d, x, r);
        std::array::from_fn(|j| b[j] - a[j])
    }
    fn vector(&self) -> Vec<f64> {
        let mut v = Vec::with_capacity(700);
        for d in 0..3 {
            for x in 0..3 {
                for a in 0..4 {
                    v.extend(self.measures(d, x, a));
                }
                for (l, r) in COMPARISONS {
                    v.extend(self.effect(d, x, l, r));
                }
            }
            for (l, r) in COMPARISONS {
                let a = self.effect(d, 0, l, r);
                let b = self.effect(d, 1, l, r);
                for j in 0..6 {
                    v.push(a[j] - b[j]);
                }
            }
        }
        v
    }
}
fn labels() -> Vec<String> {
    let mut v = Vec::new();
    let mut emit = |d, x, comparison: String| {
        for m in ["R", "S", "U", "D", "Q", "signed"] {
            v.push(format!("{d},{x},{comparison},{m}"));
        }
    };
    for d in 0..3 {
        for x in 0..3 {
            for a in 0..4 {
                emit(d, x, format!("arm{a}"));
            }
            for (l, r) in COMPARISONS {
                emit(d, x, format!("{r}-{l}"));
            }
        }
        for (l, r) in COMPARISONS {
            emit(d, 3, format!("{r}-{l}"));
        }
    }
    v
}
pub(super) fn finish(
    out: &Path,
    panels: &[Totals],
    cells: &[Counts],
    margins: &Counts,
    buckets: &Counts,
) -> Result {
    let historic = Path::new(ARCHIVE);
    let mut matches = 0;
    rows(historic.join("panels.csv.gz"), |_, r| {
        let i = n(r[1]);
        let tag = r[0];
        let expected = r[2].parse::<f64>().unwrap() / r[3].parse::<f64>().unwrap();
        let targets = [
            ("C", 2, 0, 1),
            ("C/A", 0, 0, 1),
            ("C/H", 1, 0, 1),
            ("F", 2, 2, 3),
            ("F/A", 0, 2, 3),
            ("F/H", 1, 2, 3),
        ];
        for (name, x, l, a) in targets {
            if name == tag {
                let got = panels[i].effect(2, x, l, a)[5];
                assert!((got - expected).abs() < 1e-9);
                matches += 1;
            }
        }
        let f: Vec<_> = tag.split('/').collect();
        if f.len() == 6
            && f[0] == "first"
            && f[4] == "score contribution"
            && (1..=3).contains(&n(f[2]))
        {
            let key = format!("{i},{},{},{},{}", f[1], f[2], f[3], f[5]);
            assert_eq!(
                100. * (*buckets.get(&key).unwrap_or(&0) as f64) / 1024.,
                expected
            );
            matches += 1;
        }
    })?;
    assert_eq!(matches, 128 * (6 + 2 * 3 * 2 * 4));
    let mut total = Totals::default();
    for p in panels {
        total.weighted(p, 1);
    }
    for (x, expected) in [[(2697, 537), (10608, 3111)], [(3773, 616), (10285, 3023)]]
        .iter()
        .enumerate()
    {
        for (a, (r, s)) in expected.iter().enumerate() {
            assert_eq!(total.counts[0][x][a][1] + total.counts[1][x][a][1], *r);
            assert_eq!(total.counts[0][x][a][2] + total.counts[1][x][a][2], *s);
        }
    }
    let keys = labels();
    let result = total.vector();
    assert_eq!(keys.len(), result.len());
    let mut samples = vec![Vec::with_capacity(10000); keys.len()];
    let mut rng = stats::Pcg::new(182016);
    let mut hash = Sha256::new();
    let mut weights = Vec::new();
    for _ in 0..10000 {
        let mut w = [0u8; 128];
        for _ in 0..128 {
            w[rng.index(7)] += 1;
        }
        hash.update(w);
        let mut t = Totals::default();
        for (j, &n) in w.iter().enumerate() {
            if n > 0 {
                t.weighted(&panels[j], n.into());
            }
        }
        for (col, a) in samples.iter_mut().zip(t.vector()) {
            col.push(a);
        }
        weights.push(w);
    }
    let digest = format!("{:x}", hash.finalize());
    assert!(
        fs::read_to_string(historic.join("draw-check.txt"))?
            .lines()
            .any(|l| l == digest)
    );
    let mut intervals = csv(
        &out.join("intervals.csv"),
        "direction,prefix,comparison,measure,estimate,lo,hi,undefined_draws",
    )?;
    let mut registered = BTreeMap::new();
    for ((key, estimate), draws) in keys.iter().zip(result).zip(samples) {
        let undefined = draws.iter().filter(|v| !v.is_finite()).count();
        let [lo, hi] = stats::bounds(draws);
        writeln!(intervals, "{key},{estimate},{lo},{hi},{undefined}")?;
        registered.insert(key.to_string(), [estimate, lo, hi]);
    }
    intervals.flush()?;
    let mut checked = 0;
    rows(historic.join("intervals.csv"), |_, r| {
        for (tag, l, a) in [("C", 0, 1), ("F", 2, 3)] {
            for (x, suf) in [(0, "/A"), (1, "/H"), (2, "")] {
                if r[0] == format!("{tag}{suf}") {
                    stats::compare(
                        registered[&format!("2,{x},{a}-{l},signed")],
                        [1, 2, 3].map(|j| r[j].parse().unwrap()),
                        r[0],
                    );
                    checked += 1;
                }
            }
        }
    })?;
    assert_eq!(checked, 6);
    let mut pfile = csv(
        &out.join("panel-totals.csv"),
        "panel,direction,prefix,arm,assigned,reversal,sham,signed",
    )?;
    for (i, p) in panels.iter().enumerate() {
        for d in 0..2 {
            for x in 0..2 {
                for a in 0..4 {
                    let [n, r, s, z] = p.counts[d][x][a];
                    assert_eq!(n, 512);
                    writeln!(pfile, "{i},{d},{x},{a},{n},{r},{s},{z}")?;
                }
            }
        }
    }
    pfile.flush()?;
    let mut f = csv(
        &out.join("transitions.csv"),
        "scale,prefix,from_arm,to_arm,from_state,to_state,n,assigned,percent,lo,hi,R_contribution,S_contribution,U_contribution,D_contribution,signed_contribution",
    )?;
    let mut panel_file = csv(
        &out.join("panel-transitions.csv"),
        "panel,scale,prefix,from_arm,to_arm,from_state,to_state,n,assigned",
    )?;
    for x in 0..3 {
        for (l, r) in COMPARISONS {
            for kind in ["switch", "score"] {
                let domain = if kind == "switch" { 0..4 } else { -1..2 };
                let mut sums = BTreeMap::new();
                let mut contributions = [0.; 5];
                let den = if x == 2 { 2048 } else { 1024 };
                let mut all = 0;
                for a in domain.clone() {
                    for b in domain.clone() {
                        let key = format!("{kind},{x},{l},{r},{a},{b}");
                        let c: Vec<_> = cells.iter().map(|m| *m.get(&key).unwrap_or(&0)).collect();
                        let count: i64 = c.iter().sum();
                        all += count;
                        for (i, v) in c.iter().enumerate() {
                            writeln!(panel_file, "{i},{key},{v},{den}")?;
                        }
                        let frequency = count as f64 * 100. / (den * 128) as f64;
                        let draws = weights
                            .iter()
                            .map(|w| {
                                100. * c.iter().zip(w).map(|(n, k)| n * i64::from(*k)).sum::<i64>()
                                    as f64
                                    / (den * 128) as f64
                            })
                            .collect();
                        let [lo, hi] = stats::bounds(draws);
                        let rev = ((b & 1) - (a & 1)) as f64;
                        let sham = ((b >> 1) - (a >> 1)) as f64;
                        let v = if kind == "switch" {
                            [rev, sham, (rev + sham) / 2., rev - sham, 0.]
                        } else {
                            [0., 0., 0., 0., (b - a) as f64]
                        }
                        .map(|v| v * frequency);
                        for (j, t) in v.iter().enumerate() {
                            contributions[j] += t;
                        }
                        writeln!(
                            f,
                            "{key},{count},{},{frequency},{lo},{hi},{},{},{},{},{}",
                            den * 128,
                            v[0],
                            v[1],
                            v[2],
                            v[3],
                            v[4]
                        )?;
                        *sums.entry((l, a)).or_insert(0) += count;
                        *sums.entry((r, b)).or_insert(0) += count;
                        if x == 2 && l == 0 && r == 1 && kind == "switch" {
                            assert_eq!(
                                count,
                                [
                                    [235271, 14230, 2021, 3376],
                                    [3006, 2692, 139, 256],
                                    [513, 79, 135, 49],
                                    [143, 76, 23, 135]
                                ][a as usize][b as usize]
                            );
                        }
                    }
                }
                assert_eq!(all, den * 128);
                for ((arm, state), v) in sums {
                    assert_eq!(
                        v,
                        *margins
                            .get(&format!("{kind},{x},{l},{r},{arm},{state}"))
                            .unwrap_or(&0)
                    );
                }
                let delta = total.effect(2, x, l, r);
                for j in if kind == "switch" { 0..4 } else { 4..5 } {
                    assert!((contributions[j] - delta[if j == 4 { 5 } else { j }]).abs() < 1e-9);
                }
            }
        }
    }
    f.flush()?;
    panel_file.flush()?;
    Ok(())
}

/// Hold the identity of the independently trained reader fixed across prefixes.
pub(crate) fn clarify(source: &Path, out: &Path) -> Result {
    fs::create_dir(out)?;
    super::accounting::run_to(source, out)?;
    for name in ["conditional-intervals.csv", "conditional-panels.csv"] {
        assert_eq!(
            digest(File::open(out.join(name))?)?,
            digest(File::open(source.join(name))?)?
        );
    }
    let mut panels = vec![Totals::default(); 128];
    let mut seen = HashSet::new();
    rows(source.join("panel-totals.csv"), |_, r| {
        let (i, d, x, a) = (n(r[0]), n(r[1]), n(r[2]), n(r[3]));
        assert!(seen.insert((i, d, x, a)));
        panels[i].counts[d][x][a] = [4, 5, 6, 7].map(|j| r[j].parse().unwrap());
        assert_eq!(panels[i].counts[d][x][a][0], 512);
    })?;
    assert_eq!(seen.len(), 128 * 2 * 2 * 4);
    let fixed = |t: &Totals| {
        let a = t.effect(2, 0, 2, 3);
        let h = t.effect(2, 1, 3, 2);
        let relative_h = t.effect(2, 1, 2, 3);
        let pooled = t.effect(2, 2, 2, 3);
        let mean = std::array::from_fn(|j| (a[j] + h[j]) / 2.);
        let difference = std::array::from_fn(|j| a[j] - h[j]);
        for j in 0..6 {
            assert!((2. * mean[j] - (a[j] - relative_h[j])).abs() < 1e-9);
            if j != 4 {
                assert!((difference[j] - 2. * pooled[j]).abs() < 1e-9);
            }
        }
        [a, h, mean, difference]
    };
    let mut full = Totals::default();
    for t in &panels {
        full.weighted(t, 1);
    }
    let point = fixed(&full);
    let mut rng = stats::Pcg::new(182016);
    let mut draws: [[Vec<f64>; 6]; 4] = Default::default();
    for _ in 0..10000 {
        let mut w = [0u8; 128];
        for _ in 0..128 {
            w[rng.index(7)] += 1;
        }
        let mut t = Totals::default();
        for (p, n) in panels.iter().zip(w) {
            if n > 0 {
                t.weighted(p, i64::from(n));
            }
        }
        for (i, v) in fixed(&t).into_iter().enumerate() {
            for (j, z) in v.into_iter().enumerate() {
                draws[i][j].push(z);
            }
        }
    }
    let mut file = csv(
        &out.join("fixed-controller.csv"),
        "history_or_contrast,measure,H_prime_minus_A_prime,lower,upper",
    )?;
    for (i, v) in draws.into_iter().enumerate() {
        for (j, draw) in v.into_iter().enumerate() {
            let [l, h] = stats::bounds(draw);
            writeln!(
                file,
                "{},{},{},{l},{h}",
                [
                    "A-built",
                    "H-built",
                    "equal-weight average",
                    "A-built minus H-built"
                ][i],
                ["R", "S", "U", "D", "Q", "signed"][j],
                point[i][j]
            )?;
        }
    }
    file.flush()?;
    Ok(())
}
