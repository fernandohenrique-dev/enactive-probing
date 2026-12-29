//! Archive validation uses only the exported fields, independent of the simulator.
use super::*;
mod audit;
mod inference;
mod mechanisms;
mod report;
mod tables;
use flate2::{Compression, write::GzEncoder};
const NAMES: [&str; 6] = ["assays", "life", "offers", "outcomes", "trace", "visits"];
fn tables18(stage: &Path, manifest: &Path) -> Result {
    let expected = fs::read_to_string(manifest)?;
    for i in 0..128 {
        let name = format!("{i:03}-tables.csv.gz");
        let f = stage.join("data").join(&name);
        let raw = stage.join("raw").join(format!("{i:03}-tables.csv"));
        let packed = digest(File::open(&f)?)?;
        assert!(expected.lines().any(|l| l == format!("{packed}  {name}")));
        let hash = digest(input(&f)?)?;
        assert_eq!(hash, digest(File::open(&raw)?)?);
        let mut seen = [[false; 144]; 4];
        assert_eq!(
            rows(raw, |_, r| {
                assert_eq!((n(r[0]), n(r[2])), (i, 256));
                let c = ["A", "H", "Ap", "Hp"]
                    .iter()
                    .position(|v| *v == r[1])
                    .unwrap();
                assert!(!std::mem::replace(&mut seen[c][n(r[3])], true));
                for v in &r[4..6] {
                    assert!(v.parse::<f64>().unwrap().is_finite());
                }
            })?,
            576
        );
        println!("{i:03} {packed} {hash}");
    }
    Ok(())
}
fn pack_panel(src: &Path, dest: &Path, i: usize, names: &[&str]) -> io::Result<()> {
    let mut log = output(&dest.join(format!("{i:03}-manifest.csv")))?;
    writeln!(
        log,
        "stream,raw_bytes,packed_bytes,raw_sha256,packed_sha256"
    )?;
    for name in names {
        let source = src.join(format!("{i:03}-{name}.csv"));
        let packed = dest.join(format!("{i:03}-{name}.csv.gz"));
        let mut gz = GzEncoder::new(output(&packed)?, Compression::fast());
        let sz = io::copy(&mut BufReader::new(File::open(&source)?), &mut gz)?;
        gz.finish()?.flush()?;
        let hash = digest(File::open(source)?)?;
        assert_eq!(hash, digest(input(&packed)?)?);
        writeln!(
            log,
            "{name},{sz},{},{hash},{}",
            packed.metadata()?.len(),
            digest(File::open(packed)?)?
        )?;
    }
    log.flush()
}
pub(super) fn pack(src: &Path, dest: &Path, count: usize, names: &[&str]) -> Result {
    fs::create_dir(dest)?;
    std::thread::scope(|scope| -> io::Result<()> {
        let jobs: Vec<_> = (0..count.min(6))
            .map(|lane| {
                scope.spawn(move || -> io::Result<()> {
                    for i in (lane..count).step_by(6) {
                        pack_panel(src, dest, i, names)?;
                    }
                    Ok(())
                })
            })
            .collect();
        for j in jobs {
            j.join().unwrap()?;
        }
        Ok(())
    })?;
    Ok(())
}
pub fn run(args: &[String]) -> Result {
    match args {
        [op, analysis, mech, dest] if op == "report" => {
            report::run(analysis.as_ref(), mech.as_ref(), dest.as_ref())
        }
        [op, src, dest] if op == "pack-feedback" => {
            pack(src.as_ref(), dest.as_ref(), 128, &["new-feedback"])
        }
        [op, src, dest] if op == "manifest" || op == "feedback-manifest" => {
            let mut f = output(Path::new(dest))?;
            writeln!(
                f,
                "panel,stream,raw_bytes,packed_bytes,raw_sha256,packed_sha256"
            )?;
            for i in 0..128 {
                let p = Path::new(src).join(format!("{i:03}-manifest.csv"));
                let text = fs::read_to_string(p)?;
                assert_eq!(text.lines().count(), if op == "manifest" { 7 } else { 2 });
                for line in text.lines().skip(1) {
                    writeln!(f, "{i},{line}")?;
                }
            }
            f.flush()?;
            Ok(())
        }
        [op, src, out] if op == "intervals" => inference::from_csv(src.as_ref(), out.as_ref()),
        [op, src, out] if op == "mechanisms" => mechanisms::run(src.as_ref(), out.as_ref()),
        [op, archive, dest] if op == "bundle-tables" => {
            tables::bundle(archive.as_ref(), dest.as_ref())
        }
        [op, src, manifest, dest] if op == "restore-tables" => {
            tables::restore(src.as_ref(), manifest.as_ref(), dest.as_ref())
        }
        [op, src, dest, mode] if op == "analyze" => {
            let bench = match mode.as_str() {
                "bench" => true,
                "full" => false,
                _ => return Err("expected bench or full".into()),
            };
            let dest = Path::new(dest);
            fs::create_dir(dest)?;
            let mut summary = audit::Summary::default();
            let mut panels = Vec::new();
            let audit_time = std::time::Instant::now();
            for i in 0..if bench { 1 } else { 128 } {
                panels.push(audit::panel(
                    src.as_ref(),
                    i,
                    if bench { 30_000_000 } else { 20_000_000 },
                    &mut summary,
                )?);
            }
            summary.save(dest)?;
            eprintln!(
                "archive verification seconds {:.3}",
                audit_time.elapsed().as_secs_f64()
            );
            let bootstrap_time = std::time::Instant::now();
            inference::run(dest, &panels, bench)?;
            eprintln!(
                "bootstrap seconds {:.3}",
                bootstrap_time.elapsed().as_secs_f64()
            );
            Ok(())
        }
        [op, archive, manifest] if op == "tables" => tables18(archive.as_ref(), manifest.as_ref()),
        [op, src, dest, count] if op == "pack" => {
            pack(src.as_ref(), dest.as_ref(), n(count), &NAMES)
        }
        _ => Err("research 20 tables ARCHIVE MANIFEST | pack RAW NEW_PACKED PANELS".into()),
    }
}
