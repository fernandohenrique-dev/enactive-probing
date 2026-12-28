//! Archive complete panel files and independently reconstruct the primary score.
use super::*;
use std::collections::BTreeMap;
const FILES: [&str; 8] = [
    "assays", "behavior", "first", "late", "lives", "tables", "trace", "training",
];
pub fn pack(raw: &Path, dest: &Path) -> Result {
    fs::create_dir(dest)?;
    let mut manifest = output(&dest.join("SHA256SUMS"))?;
    for i in 0..128 {
        for name in FILES {
            let key = format!("{i:03}-{name}.csv");
            let archive = dest.join(format!("{key}.gz"));
            let mut source = BufReader::new(File::open(raw.join(&key))?);
            let mut encoder =
                flate2::write::GzEncoder::new(output(&archive)?, flate2::Compression::fast());
            io::copy(&mut source, &mut encoder)?;
            encoder.finish()?.flush()?;
            let original = digest(File::open(raw.join(&key))?)?;
            assert_eq!(original, digest(input(&archive)?)?);
            writeln!(manifest, "{}  {key}.gz", digest(File::open(archive)?)?)?;
        }
        eprintln!("Archived panel {i}");
    }
    manifest.flush()?;
    Ok(())
}
pub fn primary(raw: &Path, report: &Path) -> Result {
    let mut contributions = [0.; 128];
    let mut reference = [None; 128];
    rows(report.join("panels.csv"), |_, r| {
        if r[0] == "C" {
            reference[n(r[1])] = Some(r[2].parse::<f64>().unwrap() / r[3].parse::<f64>().unwrap());
        }
    })?;
    for (i, value) in contributions.iter_mut().enumerate() {
        let file = |name: &str| {
            let path = raw.join(format!("{i:03}-{name}.csv"));
            if path.exists() {
                path
            } else {
                path.with_extension("csv.gz")
            }
        };
        let mut lives = BTreeMap::new();
        rows(file("lives"), |_, r| {
            if n(r[6]) < 2 {
                let alive = n(r[11]) == 0 || n(r[9]) >= n(r[3]) + 48;
                assert!(
                    lives
                        .insert(
                            (n(r[0]), n(r[4]), n(r[5]), n(r[6])),
                            (n(r[3]), alive, [None; 2])
                        )
                        .is_none()
                );
            }
        })?;
        rows(file("assays"), |_, r| {
            if n(r[3]) < 2 {
                let (b, alive, v) = lives
                    .get_mut(&(n(r[0]), n(r[1]), n(r[2]), n(r[3])))
                    .unwrap();
                let t = n(r[4]);
                if t == *b {
                    v[0] = Some((int(r[5]), false));
                }
                if t == *b + 48 {
                    assert_eq!(*alive, n(r[7]) > 0);
                    v[1] = Some((int(r[5]), (*b..t).contains(&n(r[6]))));
                }
            }
        })?;
        let mut total = 0i32;
        for root in 640000 + i * 256..640000 + (i + 1) * 256 {
            for k in 0..4 {
                for x in 0..2 {
                    for arm in 0..2 {
                        let (_, a, u) = lives[&(root, k, x, arm)];
                        let (_, b, v) = lives[&(root, k + 4, x, arm)];
                        assert_eq!(u[0], v[0]);
                        if !a || !b || !(0..16).contains(&u[0].unwrap().0) {
                            continue;
                        }
                        let (new, visit) = u[1].unwrap();
                        let (sham, svisit) = v[1].unwrap();
                        let positive = visit && new > 16 && sham < 16;
                        let negative = svisit && sham > 16 && new < 16;
                        total += (i32::from(positive) - i32::from(negative))
                            * if arm == 0 { -1 } else { 1 };
                    }
                }
            }
        }
        assert_eq!(lives.len(), 8192);
        *value = 100. * f64::from(total) / 2048.;
        assert_eq!(Some(*value), reference[i]);
    }
    println!(
        "All 128 panel contrasts match. Primary estimate and paired 95% limits {:?}",
        stats::Draws::new(18).ci(&contributions)
    );
    Ok(())
}
/// Summarize completed probe outcomes with their actual opportunity counts.
pub fn visits(raw: &Path, dest: &Path) -> Result {
    fs::create_dir(dest)?;
    let mut columns: BTreeMap<String, ([f64; 128], [f64; 128])> = BTreeMap::new();
    for i in 0..128 {
        let mut panel = BTreeMap::<(usize, usize, usize), [usize; 11]>::new();
        let count = rows(raw.join(format!("{i:03}-visits.csv")), |_, r| {
            let key = (n(r[2]), n(r[3]), n(r[1]) / 4);
            let s = panel.entry(key).or_default();
            let new = n(r[4]) + n(r[5]);
            let attempts = n(r[7]);
            let correct = n(r[8]);
            let alive = n(r[9]);
            let v = [
                1,
                new,
                n(r[4]),
                n(r[5]),
                n(r[6]),
                attempts,
                correct,
                alive * attempts,
                alive * correct,
                n(r[10]),
                usize::from(attempts > 0),
            ];
            for (e, a) in s.iter_mut().zip(v) {
                *e += a;
            }
        })?;
        assert_eq!(count, 40960);
        for ((x, a, w), v) in panel {
            assert_eq!(v[0], 1024);
            for (key, num, den) in [
                ("new samples", v[1], v[0]),
                ("new ordinary", v[2], v[0]),
                ("new redirected", v[3], v[0]),
                ("ordinary feedback", v[4], v[0]),
                ("redirect feedback", v[5], v[0]),
                ("redirect accuracy percent", 100 * v[6], v[5]),
                ("surviving redirect accuracy percent", 100 * v[8], v[7]),
                ("changed without visit percent", 100 * v[9], v[0]),
                (
                    "at least one redirect observation percent",
                    100 * v[10],
                    v[0],
                ),
            ] {
                let col = columns
                    .entry(format!("{x}/{a}/{w}/{key}"))
                    .or_insert(([0.; 128], [0.; 128]));
                col.0[i] = num as f64;
                col.1[i] = den as f64;
            }
        }
    }
    let draws = stats::Draws::new(18);
    let mut summary = output(&dest.join("visit-intervals.csv"))?;
    let mut panels = output(&dest.join("visit-panels.csv"))?;
    writeln!(panels, "measure,panel,numerator,denominator")?;
    writeln!(summary, "measure,estimate,lower,upper")?;
    for (key, (a, b)) in columns {
        for i in 0..128 {
            writeln!(panels, "{key},{i},{},{}", a[i], b[i])?;
        }
        let [e, l, h] = draws.ratio(&a, &b);
        writeln!(summary, "{key},{e},{l},{h}")?;
    }
    panels.flush()?;
    summary.flush()?;
    let mut rng = stats::Pcg::new(182016);
    let mut hash = Sha256::new();
    for _ in 0..10000 {
        let mut counts = [0u8; 128];
        for _ in 0..128 {
            counts[rng.index(7)] += 1;
        }
        hash.update(counts);
    }
    fs::write(
        dest.join("draw-check.txt"),
        format!(
            "SHA-256 of 10000 consecutive 128-byte panel count vectors in draw order\n{:x}\n",
            hash.finalize()
        ),
    )?;
    Ok(())
}
