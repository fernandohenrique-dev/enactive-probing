//! Common paired PCG64 panel draws. All comparisons in points.
use super::*;
use audit::{GROUPS, Panel};
const DRAWS: usize = 100_000;
const M: [&str; 10] = [
    "D",
    "R",
    "S",
    "U",
    "survival_R",
    "survival_S",
    "lifetime_R",
    "lifetime_S",
    "signed",
    "Q",
];
const LAB: [&str; 9] = [
    "E",
    "I",
    "J",
    "unrestricted",
    "regularity",
    "ordering",
    "E_minus_unrestricted",
    "I_minus_unrestricted",
    "J_minus_unrestricted",
];
type Arms = [[f64; 7]; 4];
fn metrics(a: [f64; 7]) -> [f64; 10] {
    let [r, s, ar, as_, lr, ls, signed] = a;
    [
        r - s,
        r,
        s,
        (r + s) / 2.,
        ar,
        as_,
        lr / 4096.,
        ls / 4096.,
        signed,
        100. * r / (r + s),
    ]
}
fn measures(a: Arms) -> [[f64; 10]; 9] {
    let v = a.map(metrics);
    std::array::from_fn(|i| {
        std::array::from_fn(|m| match i {
            0..=3 => v[i][m],
            4 => v[0][m] - (v[1][m] + v[2][m]) / 2.,
            5 => v[1][m] - v[2][m],
            _ => v[i - 6][m] - v[3][m],
        })
    })
}
fn percent(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let r = p * (sorted.len() - 1) as f64;
    let i = r.floor() as usize;
    sorted[i] + (sorted[r.ceil() as usize] - sorted[i]) * r.fract()
}
fn write_row(
    f: &mut BufWriter<File>,
    g: &str,
    lab: &str,
    m: usize,
    point: f64,
    mut v: Vec<f64>,
    protected: bool,
) -> Result {
    let total = v.len();
    v.retain(|x| x.is_finite());
    v.sort_unstable_by(f64::total_cmp);
    let [lo, hi] = [0.025, 0.975].map(|p| percent(&v, p));
    let [al, ah] =
        [0.0015625, 0.9984375].map(|p| if protected { percent(&v, p) } else { f64::NAN });
    writeln!(
        f,
        "{g},{lab},{},{point:.7},{lo:.7},{hi:.7},{al:.7},{ah:.7},{}",
        M[m],
        total - v.len()
    )?;
    Ok(())
}
fn draw(panels: &[Arms], indices: &[u8]) -> Arms {
    let mut a = [[0.; 7]; 4];
    for &idx in indices {
        let p = &panels[usize::from(idx)];
        for j in 0..4 {
            for m in 0..7 {
                a[j][m] += p[j][m];
            }
        }
    }
    a
}
pub(super) fn run(out: &Path, panels: &[Panel], bench: bool) -> Result {
    assert_eq!(panels.len(), if bench { 1 } else { 128 });
    let mut pcg = stats::Pcg::new(202016);
    let draws: Vec<u8> = (0..DRAWS * 128).map(|_| pcg.index(7) as u8).collect();
    fs::write(
        out.join("draws.sha256"),
        format!("{}  panel_indices_u8_draw_major\n", digest(&draws[..])?),
    )?;
    let mut table = output(&out.join("panel-contributions.csv"))?;
    writeln!(
        table,
        "panel,group,schedule,pairs,rev_switch,sham_switch,rev_alive,sham_alive,rev_bouts,sham_bouts,signed_sum"
    )?;
    for (i, pan) in panels.iter().enumerate() {
        for (g, group) in pan.iter().enumerate() {
            for (j, v) in group.iter().enumerate() {
                writeln!(
                    table,
                    "{i},{},{},{}",
                    GROUPS[g],
                    LAB[j],
                    v.iter().map(i64::to_string).collect::<Vec<_>>().join(",")
                )?;
            }
        }
    }
    table.flush()?;
    let mut result = output(&out.join("intervals.csv"))?;
    writeln!(
        result,
        "group,contrast,measure,estimate,lo95,hi95,lo_adjusted,hi_adjusted,undefined_draws"
    )?;
    let mut incoming: Vec<Vec<f64>> = (0..20).map(|_| Vec::new()).collect();
    let mut apoint = [0.; 20];
    let indices: Vec<_> = (0..128).collect();
    for (g, name) in GROUPS.iter().enumerate() {
        // Balance is an invariant: averaging these scaled panel totals recovers pooled ratios.
        let denom = panels[0][g][0][0];
        let scaled: Vec<Arms> = (0..128)
            .map(|i| {
                panels[if bench { 0 } else { i }][g].map(|v| {
                    assert_eq!(v[0], denom);
                    v[1..]
                        .try_into()
                        .map(|a: [i64; 7]| a.map(|n| 100. * n as f64 / (128 * denom) as f64))
                        .unwrap()
                })
            })
            .collect();
        let point = measures(draw(&scaled, &indices));
        let mut dist: Vec<Vec<f64>> = (0..90).map(|_| Vec::with_capacity(DRAWS)).collect();
        for indices in draws.chunks_exact(128) {
            let obs = measures(draw(&scaled, indices));
            for (j, &v) in obs.iter().flatten().enumerate() {
                dist[j].push(v);
            }
        }
        if g == 5 {
            for j in 0..20 {
                incoming[j] = dist[40 + j].clone();
                apoint[j] = point[4 + j / 10][j % 10];
            }
        }
        if g == 6 {
            for j in 0..20 {
                let d = dist[40 + j]
                    .iter()
                    .zip(&incoming[j])
                    .map(|(h, a)| h - a)
                    .collect();
                write_row(
                    &mut result,
                    "incoming_H_minus_A",
                    LAB[4 + j / 10],
                    j % 10,
                    point[4 + j / 10][j % 10] - apoint[j],
                    d,
                    false,
                )?;
            }
        }
        for (j, v) in dist.into_iter().enumerate() {
            let (a, m) = (j / 10, j % 10);
            write_row(
                &mut result,
                name,
                LAB[a],
                m,
                point[a][m],
                v,
                g == 0 && (4..6).contains(&a) && m < 8,
            )?;
        }
        result.flush()?;
    }
    Ok(())
}
#[test]
fn contrast_and_bounds() {
    let a = [
        [8., 2., 60., 85., 30000., 40000., 4.],
        [5., 4., 80., 60., 40000., 30000., 0.],
        [7., 1., 75., 77., 33333., 33333., 2.],
        [0.; 7],
    ];
    let b = [a[0], a[2], a[1], a[3]];
    for j in [4, 5] {
        let v = measures(a)[j];
        assert_eq!(v[0], v[1] - v[2]);
        assert_eq!(v[3], (v[1] + v[2]) / 2.);
        assert_eq!(v[0], measures(b)[j][0] * if j == 5 { -1. } else { 1. });
    }
    assert!(metrics([0.; 7])[9].is_nan());
    assert_eq!(percent(&[0., 100.], 0.025), 2.5);
}

// A public reproduction entry point needs only the small integer panel table.
pub(super) fn from_csv(source: &Path, dest: &Path) -> Result {
    let mut panels = vec![[[[0i64; 8]; 4]; 13]; 128];
    let count = rows(source.to_owned(), |line, r| {
        let i = line / 52;
        let g = line / 4 % 13;
        let arm = line % 4;
        assert_eq!((n(r[0]), r[1], r[2]), (i, GROUPS[g], LAB[arm]));
        panels[i][g][arm] = std::array::from_fn(|j| r[j + 3].parse().unwrap());
    })?;
    assert_eq!(count, 128 * 13 * 4);
    fs::create_dir(dest)?;
    run(dest, &panels, false)
}
