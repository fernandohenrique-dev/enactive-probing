use super::*;
const LABELS: [&str; 13] = [
    "EE", "UE", "EU", "UU", "UE-EE", "UU-EU", "EU-EE", "UU-UE", "B", "C", "G", "J", "T",
];
const MEASURES: [&str; 10] = [
    "D",
    "R",
    "S",
    "M",
    "survival_R",
    "survival_S",
    "lifetime_R",
    "lifetime_S",
    "signed",
    "Q",
];
const DRAWS: usize = 100_000;
type Arms = [[i64; 8]; 4];
type Values = [[f64; 10]; 13];
fn arm(v: [i64; 8]) -> [f64; 10] {
    let [n, r, s, ar, as_, lr, ls, signed] = v;
    let scale = 100. / n as f64;
    let v = [
        (r - s) as f64,
        r as f64,
        s as f64,
        (r + s) as f64 / 2.,
        ar as f64,
        as_ as f64,
        lr as f64 / 4096.,
        ls as f64 / 4096.,
        signed as f64,
        r as f64 * n as f64 / (r + s) as f64,
    ];
    v.map(|x| x * scale)
}
fn calc(sums: Arms) -> Values {
    let [ee, ue, eu, uu] = sums.map(arm);
    let mut out = [[0.; 10]; 13];
    for j in 0..10 {
        let (b0, b1, c0, c1) = (ue[j] - ee[j], uu[j] - eu[j], eu[j] - ee[j], uu[j] - ue[j]);
        let values = [
            ee[j],
            ue[j],
            eu[j],
            uu[j],
            b0,
            b1,
            c0,
            c1,
            (b0 + b1) / 2.,
            (c0 + c1) / 2.,
            eu[j] - ue[j],
            c1 - c0,
            uu[j] - ee[j],
        ];
        for (row, value) in out.iter_mut().zip(values) {
            row[j] = value;
        }
    }
    out
}
fn combined(panels: &[Arms], indices: &[u8]) -> Arms {
    let mut result = [[0i64; 8]; 4];
    for &i in indices {
        let p = &panels[i as usize];
        for a in 0..4 {
            for m in 0..8 {
                result[a][m] += p[a][m];
            }
        }
    }
    result
}
fn protected(c: usize, m: usize) -> bool {
    (c >= 4 && m == 0) || (matches!(c, 4 | 6 | 12) && m < 8)
}
fn quantile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let r = p * (sorted.len() - 1) as f64;
    let a = sorted[r.floor() as usize];
    a + (sorted[r.ceil() as usize] - a) * r.fract()
}
fn limits(v: &mut Vec<f64>) -> [f64; 4] {
    v.retain(|x| x.is_finite());
    v.sort_unstable_by(f64::total_cmp);
    [0.025, 0.975, 1. / 1200., 1199. / 1200.].map(|p| quantile(v, p))
}
fn draws() -> Vec<u8> {
    let mut rng = stats::Pcg::new(212021);
    (0..128 * DRAWS).map(|_| rng.index(7) as u8).collect()
}
type Bounds = [[[f64; 2]; 8]; 13];
fn verdict([lo, hi]: [f64; 2], margin: f64) -> &'static str {
    if lo > margin {
        "positive"
    } else if hi < -margin {
        "negative"
    } else if lo > -margin && hi < margin {
        "small"
    } else {
        "unresolved"
    }
}
fn decision(b: Bounds) -> String {
    let mut output = String::from("contrast,measure,classification,first_missed_condition\n");
    for c in [10, 11] {
        output.push_str(&format!("{},D,{},NA\n", LABELS[c], verdict(b[c][0], 0.5)));
    }
    for c in [4, 6, 12] {
        let v = b[c];
        let passed = [
            v[0][0] > 1.,
            v[1][0] > 0.,
            v[2][1] < 1.,
            v[4][0] > -2.,
            v[5][0] > -2.,
            v[6][0] > -2.,
            v[7][0] > -2.,
        ];
        let first = passed
            .iter()
            .position(|p| !*p)
            .map_or("none", |j| MEASURES[[0, 1, 2, 4, 5, 6, 7][j]]);
        output.push_str(&format!(
            "{},D,{},{}\n{},M,{},NA\n",
            LABELS[c],
            verdict(v[0], 1.),
            first,
            LABELS[c],
            verdict(v[3], 1.)
        ));
    }
    output
}
pub(super) fn run(out: &Path, all: &Totals) -> Result {
    let indices = draws();
    fs::write(
        out.join("draws.sha256"),
        format!("{}  panel_indices_u8_draw_major\n", digest(&indices[..])?),
    )?;
    let mut panels = output(&out.join("panels.csv"))?;
    writeln!(
        panels,
        "panel,group,arm,assigned,R,S,alive_R,alive_S,bouts_R,bouts_S,signed"
    )?;
    for (i, p) in all.panels.iter().enumerate() {
        for (g, v) in p.iter().enumerate() {
            for (a, arm) in v.iter().enumerate() {
                writeln!(
                    panels,
                    "{i},{},{},{}",
                    GROUPS[g],
                    ARMS[a],
                    arm.iter().map(i64::to_string).collect::<Vec<_>>().join(",")
                )?;
            }
        }
    }
    panels.flush()?;
    let mut f = output(&out.join("intervals.csv"))?;
    writeln!(
        f,
        "group,contrast,measure,estimate,lo95,hi95,lo_adjusted,hi_adjusted,undefined"
    )?;
    let mut decisions = [[[0.; 2]; 8]; 13];
    for (g, label) in GROUPS.iter().enumerate() {
        let data: Vec<_> = (0..128)
            .map(|i| all.panels[i % all.panels.len()][g])
            .collect();
        let point = calc(combined(&data, &(0..128).collect::<Vec<_>>()));
        let mut values: Vec<Vec<f64>> = (0..130).map(|_| Vec::with_capacity(DRAWS)).collect();
        for draw in indices.chunks_exact(128) {
            let estimates = calc(combined(&data, draw));
            for (v, &value) in values.iter_mut().zip(estimates.iter().flatten()) {
                v.push(value);
            }
        }
        for (j, mut v) in values.into_iter().enumerate() {
            let (c, m) = (j / 10, j % 10);
            let [lo, hi, al, ah] = limits(&mut v);
            let adjusted = if g == 0 && protected(c, m) {
                assert_eq!(v.len(), DRAWS);
                decisions[c][m] = [al, ah];
                format!("{al},{ah}")
            } else {
                "NA,NA".into()
            };
            writeln!(
                f,
                "{label},{},{},{},{lo},{hi},{adjusted},{}",
                LABELS[c],
                MEASURES[m],
                point[c][m],
                DRAWS - v.len()
            )?;
        }
    }
    f.flush()?;
    fs::write(out.join("decisions.csv"), decision(decisions))?;
    let mut sec = output(&out.join("secondary.csv"))?;
    let mut support = output(&out.join("secondary-panels.csv"))?;
    writeln!(
        sec,
        "arm_or_initial,world,measure,numerator,support,assigned,estimate,lo95,hi95,undefined"
    )?;
    writeln!(
        support,
        "panel,arm_or_initial,world,measure,numerator,support"
    )?;
    for (key, series) in &all.secondary {
        for (i, [num, den]) in series.iter().enumerate().take(all.panels.len()) {
            writeln!(support, "{i},{key},{num},{den}")?;
        }
        let mut v = Vec::with_capacity(DRAWS);
        let bench = all.panels.len() == 1;
        let (n, d) = (
            series.iter().map(|p| p[0]).sum::<i64>(),
            series.iter().map(|p| p[1]).sum::<i64>(),
        );
        if bench {
            v.resize(DRAWS, n as f64 / d as f64);
        } else {
            for draw in indices.chunks_exact(128) {
                let (mut num, mut den) = (0, 0);
                for &j in draw {
                    let [x, y] = series[j as usize];
                    num += x;
                    den += y;
                }
                v.push(num as f64 / den as f64);
            }
        }
        let [lo, hi, _, _] = limits(&mut v);
        writeln!(
            sec,
            "{key},{n},{d},{},{},{lo},{hi},{}",
            all.panels.len() * 4096,
            n as f64 / d as f64,
            DRAWS - v.len()
        )?;
    }
    sec.flush()?;
    support.flush()?;
    Ok(())
}
// Reproduce the protected family using explicit integer coefficients in twice-point units.
// This path consumes the public contribution file and never calls calc or combined.
const MATRIX: [[i64; 4]; 9] = [
    [-2, 2, 0, 0],
    [0, 0, -2, 2],
    [-2, 0, 2, 0],
    [0, -2, 0, 2],
    [-1, 1, -1, 1],
    [-1, -1, 1, 1],
    [0, -2, 2, 0],
    [2, -2, -2, 2],
    [-2, 0, 0, 2],
];
pub(super) fn verify(src: &Path, dest: &Path) -> Result {
    fs::create_dir(dest)?;
    let mut data = Vec::new();
    rows(src.join("panels.csv"), |_, r| {
        if r[1] == "pooled" {
            assert_eq!(
                (n(r[0]), r[2], n(r[3])),
                (data.len() / 4, ARMS[data.len() % 4], 4096)
            );
            let [r, s, ar, as_, lr, ls] = std::array::from_fn(|j| i64::from(int(r[j + 4])));
            data.push([r - s, r, s, r + s, ar, as_, lr, ls]);
        }
    })?;
    assert!(matches!(data.len(), 4 | 512));
    let mut reported = BTreeMap::new();
    rows(src.join("intervals.csv"), |_, r| {
        if r[6] != "NA" {
            assert_eq!(r[0], "pooled");
            assert_eq!(n(r[8]), 0);
            let c = LABELS.iter().position(|v| *v == r[1]).unwrap();
            let m = MEASURES.iter().position(|v| *v == r[2]).unwrap();
            assert!(
                reported
                    .insert(
                        (c, m),
                        [3, 4, 5, 6, 7].map(|i| r[i].parse::<f64>().unwrap())
                    )
                    .is_none()
            );
        }
    })?;
    assert_eq!(reported.len(), 30);
    let draws = draws();
    assert_eq!(
        fs::read_to_string(src.join("draws.sha256"))?
            .split_whitespace()
            .next()
            .unwrap(),
        digest(&draws[..])?
    );
    let mut b = [[[0.; 2]; 8]; 13];
    let mut file = output(&dest.join("protected.csv"))?;
    writeln!(
        file,
        "contrast,measure,estimate,lo95,hi95,lo_adjusted,hi_adjusted"
    )?;
    for (j, coef) in MATRIX.iter().enumerate() {
        let c = j + 4;
        let width = if matches!(j, 0 | 2 | 8) { 8 } else { 1 };
        for m in 0..width {
            let mut panel = [0i64; 128];
            for (i, p) in panel.iter_mut().enumerate() {
                *p = (0..4)
                    .map(|a| coef[a] * data[(i * 4 + a) % data.len()][m])
                    .sum();
            }
            let scale = 100. / (2. * 4096. * 128. * [1., 1., 1., 2., 1., 1., 4096., 4096.][m]);
            let mut values: Vec<i64> = draws
                .chunks_exact(128)
                .map(|draw| draw.iter().map(|&ix| panel[ix as usize]).sum())
                .collect();
            values.sort_unstable();
            let mut check = [0.; 5];
            check[0] = panel.iter().sum::<i64>() as f64 * scale;
            for (k, (num, den)) in [(1, 40), (39, 40), (1, 1200), (1199, 1200)]
                .into_iter()
                .enumerate()
            {
                let n = (DRAWS - 1) * num;
                let a = n / den;
                let rem = (n % den) as i64;
                check[k + 1] = ((den as i64 - rem) * values[a] + rem * values[a + 1]) as f64
                    * scale
                    / den as f64;
            }
            for (a, z) in check.iter().zip(reported[&(c, m)]) {
                assert!(
                    (a - z).abs() < 1e-10,
                    "{} {} {a} {z}",
                    LABELS[c],
                    MEASURES[m]
                );
            }
            b[c][m] = [check[3], check[4]];
            writeln!(
                file,
                "{},{},{}",
                LABELS[c],
                MEASURES[m],
                check
                    .iter()
                    .map(f64::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            )?;
        }
    }
    file.flush()?;
    audit_decisions(&src.join("decisions.csv"), &b)?;
    let verdicts = decision(b);
    assert_eq!(verdicts, fs::read_to_string(src.join("decisions.csv"))?);
    fs::write(dest.join("decisions.csv"), verdicts)?;
    println!("Reconciled 30 protected estimates, both interval levels, decisions and draw digest.");
    Ok(())
}
#[test]
fn matrix_and_limits() {
    for d in [
        [0, 0, 0, 0],
        [0, 3, 0, 3],
        [0, 0, 3, 3],
        [0, -1, 1, 0],
        [1, 0, 0, 1],
    ] {
        let p = d.map(|x| [100, x, 0, 0, 0, 0, 0, 0]);
        let values = calc(p);
        for (i, coeff) in MATRIX.iter().enumerate() {
            let exact: i64 = coeff.iter().zip(d).map(|(c, v)| c * v).sum();
            assert_eq!(values[i + 4][0], exact as f64 / 2.);
        }
        let swap = calc([p[0], p[2], p[1], p[3]]);
        for (a, b) in [(8, 9), (9, 8), (11, 11), (12, 12)] {
            assert_eq!(values[a][0], swap[b][0]);
        }
        assert_eq!(values[10][0], -swap[10][0]);
    }
    assert!(arm([1, 0, 0, 1, 1, 1, 2, 2])[9].is_nan());
    assert_eq!(verdict([0.5, 0.8], 0.5), "unresolved");
    assert_eq!(verdict([-0.4, 0.4], 0.5), "small");
    assert_eq!(quantile(&[0., 1200.], 1. / 1200.), 1.);
    assert_eq!(
        (4..13)
            .flat_map(|c| (0..8).map(move |m| (c, m)))
            .filter(|&(c, m)| protected(c, m))
            .count(),
        30
    );
}

// Check gate order independently of the classifier used to generate decisions.csv.
fn audit_decisions(path: &Path, bounds: &Bounds) -> Result {
    let pairs = [
        (10, 0),
        (11, 0),
        (4, 0),
        (4, 3),
        (6, 0),
        (6, 3),
        (12, 0),
        (12, 3),
    ];
    let count = rows(path.to_owned(), |i, r| {
        let (contrast, measure) = pairs[i];
        assert_eq!((r[0], r[1]), (LABELS[contrast], MEASURES[measure]));
        let table = bounds[contrast];
        let [lower, upper] = table[measure];
        let threshold = if matches!(contrast, 10 | 11) { 0.5 } else { 1. };
        let class = match r[2] {
            "small" => lower.abs().max(upper.abs()) < threshold,
            "positive" => lower > threshold,
            "negative" => upper < -threshold,
            "unresolved" => {
                (lower..=upper).contains(&threshold) || (lower..=upper).contains(&-threshold)
            }
            _ => false,
        };
        assert!(class);
        if measure == 3 || matches!(contrast, 10 | 11) {
            assert_eq!(r[3], "NA");
            return;
        }
        let margins = [
            (0, table[0][0] - 1.),
            (1, table[1][0]),
            (2, 1. - table[2][1]),
            (4, table[4][0] + 2.),
            (5, table[5][0] + 2.),
            (6, table[6][0] + 2.),
            (7, table[7][0] + 2.),
        ];
        let failure = margins.iter().find(|(_, slack)| *slack <= 0.);
        assert_eq!(r[3], failure.map_or("none", |(m, _)| MEASURES[*m]));
    })?;
    assert_eq!(count, pairs.len());
    Ok(())
}
#[test]
fn strict_safeguards() {
    let mut b = [[[0.; 2]; 8]; 13];
    b[4][0] = [1.01, 2.];
    b[4][1] = [0.01, 2.];
    b[4][2] = [-0.1, 1.];
    assert!(decision(b).contains("UE-EE,D,positive,S"));
    b[4][2][1] = 0.99;
    b[4][7][0] = -2.;
    assert!(decision(b).contains("UE-EE,D,positive,lifetime_S"));
    b[4][7][0] = -1.99;
    assert!(decision(b).contains("UE-EE,D,positive,none"));
    b[4][0][0] = 1.;
    assert!(decision(b).contains("UE-EE,D,unresolved,D"));
}
